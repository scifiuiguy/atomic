use std::collections::{HashMap, HashSet};

use atomic_graph::{EdgeKind, VplGraph, VplNode};
use atomic_ir::{IrOp, MethodIr, NodeIr};

use crate::registry::TranspileError;

#[derive(Debug, Clone)]
pub struct TickPlan {
    pub exec_order: Vec<String>,
}

pub fn build_tick_plan(graph: &VplGraph) -> Result<TickPlan, TranspileError> {
    let mut entries: Vec<String> = Vec::new();
    for node in &graph.nodes {
        if node.symbol_id == "OnTick" {
            entries.push(node.node_id.clone());
        }
    }
    if entries.is_empty() {
        return Err(crate::registry::err(
            "python_bpy tick plan: no OnTick node in graph",
        ));
    }

    let exec_adj = exec_adjacency(graph);
    let mut order = Vec::new();
    let mut visited = HashSet::new();
    let mut cur = entries[0].clone();
    loop {
        if let Some(nexts) = exec_adj.get(&cur) {
            if let Some(nxt) = nexts.first() {
                if visited.insert(nxt.clone()) {
                    order.push(nxt.clone());
                    cur = nxt.clone();
                    continue;
                }
            }
        }
        break;
    }

    Ok(TickPlan { exec_order: order })
}

fn exec_adjacency(graph: &VplGraph) -> HashMap<String, Vec<String>> {
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for edge in &graph.edges {
        if edge.edge_kind != EdgeKind::Exec {
            continue;
        }
        adj.entry(edge.from.node_id.clone())
            .or_default()
            .push(edge.to.node_id.clone());
    }
    adj
}

pub fn data_sources(graph: &VplGraph) -> HashMap<(String, String), (String, String)> {
    let mut map = HashMap::new();
    for edge in &graph.edges {
        if edge.edge_kind != EdgeKind::Data {
            continue;
        }
        map.insert(
            (edge.to.node_id.clone(), edge.to.port_id.clone()),
            (edge.from.node_id.clone(), edge.from.port_id.clone()),
        );
    }
    map
}

pub fn on_exec_method(node: &VplNode) -> Option<MethodIr> {
    let ir_val = node.ir.as_ref()?;
    let ir: NodeIr = serde_json::from_value(ir_val.clone()).ok()?;
    ir.methods
        .into_iter()
        .find(|m| m.method_id == "on_exec")
}

pub fn const_f32_from_read(node: &VplNode) -> Option<f32> {
    let ir_val = node.ir.as_ref()?;
    let ir: NodeIr = serde_json::from_value(ir_val.clone()).ok()?;
    let method = ir.methods.iter().find(|m| m.method_id == "read")?;
    for op in &method.body {
        if let IrOp::ConstF32 { value, .. } = op {
            return Some(*value);
        }
    }
    None
}

pub fn slot_key(node_id: &str, port_id: &str) -> String {
    format!("{node_id}.{port_id}")
}