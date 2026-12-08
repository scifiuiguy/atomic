use crate::node_ir::NodeIr;
use crate::ops::IrOp;
use crate::{validate_node_ir, IrError};

/// Single IR lowering pass: normalize host `CallMethod` ops to `ForeignCall` when `binding_id` set.
pub fn normalize_node_ir(ir: &mut NodeIr) -> Result<(), IrError> {
    validate_node_ir(ir)?;
    for method in &mut ir.methods {
        let mut normalized = Vec::with_capacity(method.body.len());
        for op in std::mem::take(&mut method.body) {
            normalized.push(normalize_op(op)?);
        }
        method.body = normalized;
    }
    Ok(())
}

fn normalize_op(op: IrOp) -> Result<IrOp, IrError> {
    match op {
        IrOp::CallMethod {
            op_id,
            member_id,
            binding_id: Some(binding_id),
            args,
            result,
        } => Ok(IrOp::ForeignCall {
            op_id,
            binding_id,
            api_symbol: member_id,
            args,
            results: result.into_iter().collect(),
        }),
        other => Ok(other),
    }
}

pub fn normalize_graph_ir(graph: &mut atomic_graph::VplGraph) -> Result<(), IrError> {
    for node in &mut graph.nodes {
        let Some(ir_val) = node.ir.take() else {
            continue;
        };
        let mut ir: NodeIr = serde_json::from_value(ir_val).map_err(|e| IrError::Msg(e.to_string()))?;
        normalize_node_ir(&mut ir)?;
        node.ir = Some(serde_json::to_value(&ir).map_err(|e| IrError::Msg(e.to_string()))?);
    }
    Ok(())
}