use atomic_graph::{VplGraph, VplProject};

use crate::registry::{
    EmittedArtifact, MethodSubgraph, TranspileBackend, TranspileError, TranspileOutput,
};
use crate::TARGET_UNIVERSAL_IR;

pub struct UniversalIrBackend;

impl TranspileBackend for UniversalIrBackend {
    fn target_id(&self) -> &'static str {
        TARGET_UNIVERSAL_IR
    }

    fn emit(
        &self,
        graph: &VplGraph,
        _proj: &VplProject,
        subgraphs: &[MethodSubgraph],
    ) -> Result<TranspileOutput, TranspileError> {
        let dump = serde_json::json!({
            "graph_id": graph.id,
            "graph_version": graph.graph_version,
            "method_subgraphs": subgraphs.iter().map(|s| serde_json::json!({
                "node_id": s.node_id,
                "method_id": s.method_id,
                "subgraph_id": s.subgraph_id,
                "op_count": s.body_ops.len(),
            })).collect::<Vec<_>>(),
        });
        let content = serde_json::to_string_pretty(&dump).map_err(|e| TranspileError::Msg(e.to_string()))?;
        Ok(TranspileOutput {
            target: TARGET_UNIVERSAL_IR.to_string(),
            artifacts: vec![EmittedArtifact {
                path: "ir_dump.json".to_string(),
                content,
                line_map: None,
            }],
        })
    }
}