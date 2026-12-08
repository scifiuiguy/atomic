use atomic_graph::{VplGraph, VplProject};
use atomic_ir::IrOp;

use crate::registry::{
    EmittedArtifact, LineMapEntry, MethodSubgraph, TranspileBackend, TranspileError, TranspileOutput,
};
use crate::TARGET_STUB_PY;

pub struct StubPyBackend;

impl TranspileBackend for StubPyBackend {
    fn target_id(&self) -> &'static str {
        TARGET_STUB_PY
    }

    fn emit(
        &self,
        graph: &VplGraph,
        proj: &VplProject,
        subgraphs: &[MethodSubgraph],
    ) -> Result<TranspileOutput, TranspileError> {
        let mut lines = Vec::new();
        let mut line_map = Vec::new();
        lines.push("# Atomic stub_py transpile (Phase 0.3 — not runnable Blender code)".to_string());
        lines.push(format!("# graph: {} v{}", graph.id, graph.graph_version));
        lines.push(format!("# project graph: {}", proj.vpl_graph_file));
        lines.push(String::new());

        let mut line_no = 4u32;
        for sg in subgraphs {
            lines.push(format!(
                "# --- method subgraph {} / {} / {} ---",
                sg.node_id, sg.method_id, sg.subgraph_id
            ));
            line_no += 1;
            for op in &sg.body_ops {
                let text = format_op(op);
                lines.push(format!("# op: {text}"));
                line_map.push(LineMapEntry {
                    op_id: op.op_id().to_string(),
                    line: line_no,
                });
                line_no += 1;
            }
            lines.push(String::new());
            line_no += 1;
        }

        if subgraphs.is_empty() {
            for node in &graph.nodes {
                lines.push(format!("# node {} ({})", node.node_id, node.symbol_id));
                line_no += 1;
            }
        }

        lines.push("def __atomic_stub__():".to_string());
        lines.push("    pass".to_string());

        Ok(TranspileOutput {
            target: TARGET_STUB_PY.to_string(),
            artifacts: vec![EmittedArtifact {
                path: "stub_behavior.py".to_string(),
                content: lines.join("\n"),
                line_map: Some(line_map),
            }],
        })
    }
}

fn format_op(op: &IrOp) -> String {
    match op {
        IrOp::ForeignCall {
            binding_id,
            api_symbol,
            ..
        } => format!("foreign_call({binding_id}, {api_symbol})"),
        IrOp::CallMethod { member_id, .. } => format!("call_method({member_id})"),
        IrOp::Return { .. } => "return".to_string(),
        IrOp::SetProperty { member_id, .. } => format!("set_property({member_id})"),
        IrOp::GetProperty { member_id, .. } => format!("get_property({member_id})"),
        other => format!("{:?}", std::mem::discriminant(other)),
    }
}