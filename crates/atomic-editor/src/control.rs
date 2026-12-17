//! Line-delimited control socket for the live editor.
//!
//! Cursor's MCP process and the Quest pinch scene both speak this protocol.
//! One JSON object per line, one JSON object back.

use crate::session::EditorSession;
use anyhow::{Context, Result};
use atomic_graph::{EdgeKind, PortEndpoint, VplEdge, VplNode};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const DEFAULT_BIND: &str = "0.0.0.0:9876";

#[derive(Debug)]
pub struct Notice {
    pub flash_until: Option<Instant>,
    pub tool_until: Option<Instant>,
    pub tool_name: String,
    pub beep_pending: bool,
}

impl Default for Notice {
    fn default() -> Self {
        Self {
            flash_until: None,
            tool_until: None,
            tool_name: String::new(),
            beep_pending: false,
        }
    }
}

pub fn serve(
    bind: &str,
    session: Arc<Mutex<EditorSession>>,
    notice: Arc<Mutex<Notice>>,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(bind)?;
    eprintln!("atomic-editor: control {bind}");
    thread::Builder::new()
        .name("atomic-control".into())
        .spawn(move || {
            for conn in listener.incoming() {
                let Ok(stream) = conn else { continue };
                let session = Arc::clone(&session);
                let notice = Arc::clone(&notice);
                thread::spawn(move || {
                    let _ = handle_connection(stream, &session, &notice);
                });
            }
        })?;
    Ok(())
}

fn handle_connection(
    stream: TcpStream,
    session: &Mutex<EditorSession>,
    notice: &Mutex<Notice>,
) -> Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let reply = match apply_line(&line, session, notice) {
        Ok(v) => v,
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    };
    let mut out = reader.into_inner();
    writeln!(out, "{reply}")?;
    out.flush()?;
    Ok(())
}

pub fn apply_line(
    line: &str,
    session: &Mutex<EditorSession>,
    notice: &Mutex<Notice>,
) -> Result<Value> {
    let msg: Value = serde_json::from_str(line.trim()).context("json")?;
    let op = msg.get("op").and_then(|v| v.as_str()).unwrap_or("");
    match op {
        "pinch" => {
            let mut n = notice.lock().expect("notice");
            n.flash_until = Some(Instant::now() + Duration::from_millis(450));
            n.beep_pending = true;
            eprintln!("atomic-editor: pinch");
            Ok(json!({ "ok": true, "op": "pinch" }))
        }
        "tool" => {
            let name = msg
                .get("name")
                .and_then(|v| v.as_str())
                .context("tool name")?;
            let args = msg.get("arguments").cloned().unwrap_or(json!({}));
            let detail = {
                let mut session = session.lock().expect("session");
                apply_tool(&mut session, name, &args)?
            };
            let mut n = notice.lock().expect("notice");
            n.tool_until = Some(Instant::now() + Duration::from_millis(2500));
            n.tool_name = name.to_string();
            eprintln!("atomic-editor: tool {name}");
            Ok(json!({ "ok": true, "op": "tool", "name": name, "detail": detail }))
        }
        _ => anyhow::bail!("unknown op {op}"),
    }
}

fn apply_tool(session: &mut EditorSession, name: &str, args: &Value) -> Result<Value> {
    let save = args.get("save").and_then(|b| b.as_bool()).unwrap_or(false);
    let detail = match name {
        "layout_cluster" => {
            let snap = session.layout_cluster()?;
            json!({ "hulls": snap.hull_positions.len() })
        }
        "apply_layout" => {
            let positions = args.get("positions").context("positions")?;
            let map: HashMap<String, [f32; 3]> =
                serde_json::from_value(positions.clone()).context("positions map")?;
            session.apply_layout_positions(map)?;
            json!({ "nodes": session.graph().nodes.len() })
        }
        "add_node" => {
            let node_val = args.get("node").context("node")?;
            let node: VplNode = serde_json::from_value(node_val.clone()).context("parse node")?;
            session.add_node(node)?;
            json!({ "nodes": session.graph().nodes.len() })
        }
        "connect_nodes" => {
            let kind = args
                .get("edge_kind")
                .and_then(|k| k.as_str())
                .unwrap_or("data");
            let edge_kind = if kind == "exec" {
                EdgeKind::Exec
            } else {
                EdgeKind::Data
            };
            let edge = VplEdge {
                from: endpoint(args, "from_node_id", "from_port_id")?,
                to: endpoint(args, "to_node_id", "to_port_id")?,
                edge_kind,
            };
            session.connect_nodes(edge)?;
            json!({ "edges": session.graph().edges.len() })
        }
        _ => anyhow::bail!("unknown tool {name}"),
    };
    let saved = if save {
        session.save().is_ok()
    } else {
        false
    };
    Ok(json!({ "detail": detail, "saved": saved }))
}

fn endpoint(args: &Value, node_key: &str, port_key: &str) -> Result<PortEndpoint> {
    let node_id = args
        .get(node_key)
        .and_then(|s| s.as_str())
        .with_context(|| format!("missing {node_key}"))?
        .to_string();
    let port_id = args
        .get(port_key)
        .and_then(|s| s.as_str())
        .with_context(|| format!("missing {port_key}"))?
        .to_string();
    Ok(PortEndpoint { node_id, port_id })
}

pub fn play_beep() {
    let path = std::env::temp_dir().join("atomic-pinch.wav");
    if write_beep_wav(&path).is_err() {
        return;
    }
    let _ = std::process::Command::new("paplay").arg(&path).spawn();
}

fn write_beep_wav(path: &Path) -> std::io::Result<()> {
    let sample_rate = 22_050u32;
    let n = (sample_rate as f32 * 0.18) as usize;
    let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / sample_rate as f32;
        let env = (1.0 - t / 0.18).max(0.0);
        let s = (t * 880.0 * std::f32::consts::TAU).sin() * env * 0.45;
        let v = (s * i16::MAX as f32) as i16;
        pcm.extend_from_slice(&v.to_le_bytes());
    }
    let data_len = pcm.len() as u32;
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.extend_from_slice(&pcm);
    std::fs::write(path, wav)
}

#[cfg(test)]
mod tests {
    use super::*;
    use atomic_ir::smoke::ir_smoke_graph;
    use atomic_ir::sync_graph_from_ir;
    use atomic_graph::save_vpl;

    fn session() -> EditorSession {
        let dir = tempfile::tempdir().unwrap();
        let graph_path = dir.path().join("t.3vpl");
        let proj_path = dir.path().join("t.3vplproj");
        let mut graph = ir_smoke_graph();
        sync_graph_from_ir(&mut graph).unwrap();
        save_vpl(&graph_path, &graph).unwrap();
        std::fs::write(
            &proj_path,
            r#"{"project_version":"0.3.0","vpl_graph_file":"t.3vpl"}"#,
        )
        .unwrap();
        EditorSession::open(&proj_path).unwrap()
    }

    #[test]
    fn pinch_marks_flash_and_beep() {
        let session = Mutex::new(session());
        let notice = Mutex::new(Notice::default());
        let v = apply_line(r#"{"op":"pinch"}"#, &session, &notice).unwrap();
        assert_eq!(v["ok"], true);
        let n = notice.lock().unwrap();
        assert!(n.flash_until.is_some());
        assert!(n.beep_pending);
    }

    #[test]
    fn layout_tool_marks_notice() {
        let session = Mutex::new(session());
        let notice = Mutex::new(Notice::default());
        let v = apply_line(
            r#"{"op":"tool","name":"layout_cluster","arguments":{}}"#,
            &session,
            &notice,
        )
        .unwrap();
        assert_eq!(v["ok"], true);
        let n = notice.lock().unwrap();
        assert_eq!(n.tool_name, "layout_cluster");
        assert!(n.tool_until.is_some());
    }
}
