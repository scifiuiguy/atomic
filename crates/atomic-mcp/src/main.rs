//! MCP stdio server — glyph tools (0.1) + graph editor tools (0.5).

mod graph_tools;

use anyhow::{Context, Result};
use atomic_glyphs::{
    generate_glyph, resolve_forma_bin, GlyphCache, GlyphManifest, GlyphStyle, CachePaths,
    DEFAULT_BATCH_CONCURRENCY,
};
use atomic_graph::{validate_project, ValidateOptions};
use atomic_transpile::transpile_project_paths;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let mut stdin = BufReader::new(std::io::stdin());
    let mut stdout = std::io::stdout();
    loop {
        let msg = match read_message(&mut stdin)? {
            Some(m) => m,
            None => break,
        };
        let response = handle_message(&msg)?;
        if msg.get("id").is_some() {
            write_message(&mut stdout, &response)?;
        }
    }
    Ok(())
}

fn read_message<R: BufRead>(r: &mut R) -> Result<Option<Value>> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(rest) = line.strip_prefix("Content-Length:") {
            content_length = Some(rest.trim().parse::<usize>()?);
        }
    }
    let len = content_length.context("Content-Length header")?;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    Ok(Some(serde_json::from_slice(&buf)?))
}

fn write_message<W: Write>(w: &mut W, msg: &Value) -> Result<()> {
    let body = serde_json::to_vec(msg)?;
    write!(w, "Content-Length: {}\r\n\r\n", body.len())?;
    w.write_all(&body)?;
    w.flush()?;
    Ok(())
}

fn handle_message(msg: &Value) -> Result<Value> {
    let id = msg.get("id").cloned().unwrap_or(Value::Null);
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "atomic-mcp", "version": env!("CARGO_PKG_VERSION") }
        }),
        "tools/list" => json!({ "tools": tool_definitions() }),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            tool_call(name, args)?
        }
        "notifications/initialized" | "ping" => return Ok(json!({})),
        _ => {
            return Ok(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("unknown method {method}") }
            }));
        }
    };

    Ok(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    }))
}

fn tool_definitions() -> Vec<Value> {
    let mut tools = vec![
        json!({
            "name": "generate_glyph",
            "description": "Generate forma-backed Atomic node glyph (.glb + .3glyph) into the content-addressed cache.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol_id": { "type": "string" },
                    "glb_only": { "type": "boolean", "default": false }
                },
                "required": ["symbol_id"]
            }
        }),
        json!({
            "name": "generate_glyph_batch",
            "description": "Batch-generate glyphs from devlog manifest or symbol list with bounded concurrency.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "manifest_path": { "type": "string" },
                    "symbols": { "type": "array", "items": { "type": "string" } },
                    "jobs": { "type": "integer", "default": DEFAULT_BATCH_CONCURRENCY as i64 },
                    "glb_only": { "type": "boolean", "default": false }
                }
            }
        }),
        json!({
            "name": "list_tools",
            "description": "List Atomic MCP tools (alias for tools/list).",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "validate_project",
            "description": "Validate a .3vplproj and its linked .3vpl (project mode).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "check_glyphs": { "type": "boolean", "default": true }
                },
                "required": ["project_path"]
            }
        }),
        json!({
            "name": "transpile_project",
            "description": "Normalize IR, sync graph ports/edges, and run transpile backends.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "targets": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["project_path"]
            }
        }),
    ];
    tools.extend(graph_tools::tool_definitions());
    tools
}

fn forward_to_editor(addr: &str, name: &str, args: Value) -> Result<Value> {
    use std::net::TcpStream;
    use std::time::Duration;
    let mut stream = TcpStream::connect(addr).with_context(|| format!("editor control {addr}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(8)))?;
    stream.set_write_timeout(Some(Duration::from_secs(8)))?;
    let req = json!({ "op": "tool", "name": name, "arguments": args });
    writeln!(stream, "{req}")?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let parsed: Value = serde_json::from_str(line.trim()).unwrap_or_else(|_| {
        json!({ "ok": false, "error": "bad reply" })
    });
    if parsed.get("ok").and_then(|b| b.as_bool()) != Some(true) {
        anyhow::bail!("{parsed}");
    }
    Ok(json!({
        "content": [{ "type": "text", "text": line.trim() }]
    }))
}

fn tool_call(name: &str, args: Value) -> Result<Value> {
    match name {
        "list_tools" => Ok(json!({ "tools": tool_definitions() })),
        "generate_glyph" => {
            let symbol_id = args
                .get("symbol_id")
                .and_then(|s| s.as_str())
                .context("symbol_id")?;
            let glb_only = args
                .get("glb_only")
                .and_then(|b| b.as_bool())
                .unwrap_or(false);
            let cache = GlyphCache::new(CachePaths::from_env());
            let out = generate_glyph(
                symbol_id,
                &GlyphStyle::default(),
                &cache,
                &resolve_forma_bin(),
                glb_only,
            )?;
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&json!({
                        "cache_key": out.cache_key,
                        "glb_path": out.glb_path,
                        "glyph_path": out.glyph_path,
                    }))?
                }]
            }))
        }
        "generate_glyph_batch" => {
            let glb_only = args
                .get("glb_only")
                .and_then(|b| b.as_bool())
                .unwrap_or(false);
            let jobs = args
                .get("jobs")
                .and_then(|j| j.as_u64())
                .unwrap_or(DEFAULT_BATCH_CONCURRENCY as u64) as usize;
            let symbols: Vec<String> = if let Some(p) = args.get("manifest_path").and_then(|m| m.as_str()) {
                GlyphManifest::load(PathBuf::from(p).as_path())?
                    .entries
                    .into_iter()
                    .map(|e| e.symbol_id)
                    .collect()
            } else {
                args.get("symbols")
                    .and_then(|s| s.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let cache = Arc::new(GlyphCache::new(CachePaths::from_env()));
            let forma = Arc::new(resolve_forma_bin());
            let mut handles = Vec::new();
            let chunk_size = (symbols.len().max(1) + jobs.max(1) - 1) / jobs.max(1);
            for chunk in symbols.chunks(chunk_size.max(1)) {
                let chunk: Vec<String> = chunk.to_vec();
                let cache = Arc::clone(&cache);
                let forma = Arc::clone(&forma);
                handles.push(thread::spawn(move || {
                    chunk
                        .iter()
                        .filter_map(|sym| {
                            generate_glyph(sym, &GlyphStyle::default(), &cache, &forma, glb_only)
                                .ok()
                                .map(|o| o.cache_key)
                        })
                        .collect::<Vec<_>>()
                }));
            }
            let keys: Vec<String> = handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect();
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&json!({ "generated": keys.len(), "cache_keys": keys }))?
                }]
            }))
        }
        "validate_project" => {
            let path = args
                .get("project_path")
                .and_then(|p| p.as_str())
                .context("project_path")?;
            let check_glyphs = args
                .get("check_glyphs")
                .and_then(|b| b.as_bool())
                .unwrap_or(true);
            validate_project(
                PathBuf::from(path).as_path(),
                &ValidateOptions {
                    check_glyph_paths: check_glyphs,
                },
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&json!({ "status": "ok", "project_path": path }))?
                }]
            }))
        }
        "layout_cluster" | "apply_layout" | "add_node" | "connect_nodes" => {
            if let Ok(addr) = std::env::var("ATOMIC_CONTROL_ADDR") {
                if !addr.is_empty() {
                    return forward_to_editor(&addr, name, args);
                }
            }
            return graph_tools::tool_call(name, args);
        }
        "transpile_project" => {
            let path = args
                .get("project_path")
                .and_then(|p| p.as_str())
                .context("project_path")?;
            let targets: Vec<String> = args
                .get("targets")
                .and_then(|t| t.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let target_refs: Vec<&str> = targets.iter().map(String::as_str).collect();
            let outputs = transpile_project_paths(
                PathBuf::from(path).as_path(),
                target_refs.as_slice(),
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&outputs)?
                }]
            }))
        }
        _ => anyhow::bail!("unknown tool {name}"),
    }
}