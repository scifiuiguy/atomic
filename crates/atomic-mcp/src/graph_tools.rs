//! Phase 0.5 graph editor MCP tools (file-backed `EditorSession`).

use anyhow::{Context, Result};
use atomic_editor::EditorSession;
use atomic_graph::{EdgeKind, PortEndpoint, VplEdge, VplNode};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

pub fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "layout_cluster",
            "description": "Run cluster micro-layout solver (flow-tier Y + crossing optimizer) and write layout hints.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "save": { "type": "boolean", "default": true }
                },
                "required": ["project_path"]
            }
        }),
        json!({
            "name": "apply_layout",
            "description": "Apply explicit hull positions (node_id -> [x,y,z]) to the project graph.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "positions": {
                        "type": "object",
                        "additionalProperties": {
                            "type": "array",
                            "items": { "type": "number" },
                            "minItems": 3,
                            "maxItems": 3
                        }
                    },
                    "save": { "type": "boolean", "default": true }
                },
                "required": ["project_path", "positions"]
            }
        }),
        json!({
            "name": "add_node",
            "description": "Add a node to the linked .3vpl graph (IR-first when `ir` is provided).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "node": { "type": "object" },
                    "save": { "type": "boolean", "default": true }
                },
                "required": ["project_path", "node"]
            }
        }),
        json!({
            "name": "connect_nodes",
            "description": "Add a data or exec edge between two ports.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project_path": { "type": "string" },
                    "from_node_id": { "type": "string" },
                    "from_port_id": { "type": "string" },
                    "to_node_id": { "type": "string" },
                    "to_port_id": { "type": "string" },
                    "edge_kind": { "type": "string", "enum": ["data", "exec"], "default": "data" },
                    "save": { "type": "boolean", "default": true }
                },
                "required": ["project_path", "from_node_id", "from_port_id", "to_node_id", "to_port_id"]
            }
        }),
    ]
}

pub fn tool_call(name: &str, args: Value) -> Result<Value> {
    match name {
        "layout_cluster" => layout_cluster(args),
        "apply_layout" => apply_layout(args),
        "add_node" => add_node(args),
        "connect_nodes" => connect_nodes(args),
        _ => anyhow::bail!("unknown graph tool {name}"),
    }
}

fn project_path(args: &Value) -> Result<PathBuf> {
    Ok(PathBuf::from(
        args.get("project_path")
            .and_then(|p| p.as_str())
            .context("project_path")?,
    ))
}

fn should_save(args: &Value) -> bool {
    args.get("save").and_then(|b| b.as_bool()).unwrap_or(true)
}

fn layout_cluster(args: Value) -> Result<Value> {
    let path = project_path(&args)?;
    let mut session = EditorSession::open(&path)?;
    let snap = session.layout_cluster()?;
    if should_save(&args) {
        session.save()?;
    }
    Ok(text_json(&snap)?)
}

fn apply_layout(args: Value) -> Result<Value> {
    let path = project_path(&args)?;
    let positions_val = args.get("positions").context("positions")?;
    let map: HashMap<String, [f32; 3]> =
        serde_json::from_value(positions_val.clone()).context("positions map")?;
    let mut session = EditorSession::open(&path)?;
    session.apply_layout_positions(map)?;
    if should_save(&args) {
        session.save()?;
    }
    let layout = atomic_layout::layout_cluster(session.graph());
    Ok(text_json(&layout)?)
}

fn add_node(args: Value) -> Result<Value> {
    let path = project_path(&args)?;
    let node_val = args.get("node").context("node")?;
    let node: VplNode = serde_json::from_value(node_val.clone()).context("parse node")?;
    let mut session = EditorSession::open(&path)?;
    session.add_node(node)?;
    if should_save(&args) {
        session.save()?;
    }
    Ok(text_json(&json!({ "nodes": session.graph().nodes.len() }))?)
}

fn connect_nodes(args: Value) -> Result<Value> {
    let path = project_path(&args)?;
    let kind = args
        .get("edge_kind")
        .and_then(|k| k.as_str())
        .unwrap_or("data");
    let edge_kind = match kind {
        "exec" => EdgeKind::Exec,
        _ => EdgeKind::Data,
    };
    let edge = VplEdge {
        from: PortEndpoint {
            node_id: args
                .get("from_node_id")
                .and_then(|s| s.as_str())
                .context("from_node_id")?
                .to_string(),
            port_id: args
                .get("from_port_id")
                .and_then(|s| s.as_str())
                .context("from_port_id")?
                .to_string(),
        },
        to: PortEndpoint {
            node_id: args
                .get("to_node_id")
                .and_then(|s| s.as_str())
                .context("to_node_id")?
                .to_string(),
            port_id: args
                .get("to_port_id")
                .and_then(|s| s.as_str())
                .context("to_port_id")?
                .to_string(),
        },
        edge_kind,
    };
    let mut session = EditorSession::open(&path)?;
    session.connect_nodes(edge)?;
    if should_save(&args) {
        session.save()?;
    }
    Ok(text_json(&json!({ "edges": session.graph().edges.len() }))?)
}

fn text_json<T: serde::Serialize>(v: &T) -> Result<Value> {
    Ok(json!({
        "content": [{
            "type": "text",
            "text": serde_json::to_string(v)?
        }]
    }))
}