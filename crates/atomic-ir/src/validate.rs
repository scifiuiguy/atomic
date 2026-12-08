use std::collections::HashSet;
use atomic_graph::VplGraph;
use thiserror::Error;
use crate::node_ir::NodeIr;
use crate::IR_VERSION;

#[derive(Debug, Error)]
pub enum IrError {
    #[error("{0}")]
    Msg(String),
}

fn err(s: impl Into<String>) -> IrError {
    IrError::Msg(s.into())
}

pub fn validate_node_ir(ir: &NodeIr) -> Result<(), IrError> {
    if ir.ir_version != IR_VERSION {
        return Err(err(format!(
            "ir_version must be {IR_VERSION}, got {}",
            ir.ir_version
        )));
    }
    if ir.runtime_multiplicity < 1 {
        return Err(err("runtime_multiplicity must be >= 1"));
    }
    let mut subgraphs = HashSet::new();
    for m in &ir.methods {
        if !subgraphs.insert(m.subgraph_id.as_str()) {
            return Err(err(format!("duplicate subgraph_id {}", m.subgraph_id)));
        }
        if m.return_port_id.is_some() && !matches!(m.return_type, crate::types::IrType::Void) {
            // ok
        }
    }
    Ok(())
}

pub fn validate_graph_ir(graph: &VplGraph) -> Result<(), IrError> {
    let mut symbols = HashSet::new();
    for node in &graph.nodes {
        if !symbols.insert(node.symbol_id.as_str()) {
            return Err(err(format!(
                "duplicate symbol_id {} (one node per class file)",
                node.symbol_id
            )));
        }
        if node.runtime_multiplicity < 1 {
            return Err(err(format!(
                "node {} runtime_multiplicity must be >= 1",
                node.node_id
            )));
        }
        if let Some(ref ir_val) = node.ir {
            let ir: NodeIr =
                serde_json::from_value(ir_val.clone()).map_err(|e| err(e.to_string()))?;
            validate_node_ir(&ir)?;
        }
    }
    Ok(())
}