use std::collections::BTreeMap;
use std::sync::Arc;

use atomic_graph::{load_vpl, load_vplproj, VplGraph, VplProject};
use atomic_ir::{normalize_graph_ir, sync_graph_from_ir, IrError, NodeIr};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::stub_py::StubPyBackend;
use crate::universal_ir::UniversalIrBackend;
use crate::{TARGET_PYTHON_BPY, TARGET_STUB_PY, TARGET_UNIVERSAL_IR};

#[derive(Debug, Error)]
pub enum TranspileError {
    #[error("{0}")]
    Msg(String),
    #[error(transparent)]
    Ir(#[from] IrError),
}

fn err(s: impl Into<String>) -> TranspileError {
    TranspileError::Msg(s.into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineMapEntry {
    pub op_id: String,
    pub line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmittedArtifact {
    pub path: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_map: Option<Vec<LineMapEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranspileOutput {
    pub target: String,
    pub artifacts: Vec<EmittedArtifact>,
}

pub trait TranspileBackend: Send + Sync {
    fn target_id(&self) -> &'static str;
    fn emit(
        &self,
        graph: &VplGraph,
        proj: &VplProject,
        subgraphs: &[MethodSubgraph],
    ) -> Result<TranspileOutput, TranspileError>;
}

#[derive(Debug, Clone)]
pub struct MethodSubgraph {
    pub node_id: String,
    pub method_id: String,
    pub subgraph_id: String,
    pub body_ops: Vec<atomic_ir::IrOp>,
}

pub struct Registry {
    backends: BTreeMap<String, Arc<dyn TranspileBackend>>,
}

impl Registry {
    pub fn new_default() -> Self {
        let mut r = Self {
            backends: BTreeMap::new(),
        };
        r.register(Arc::new(UniversalIrBackend));
        r.register(Arc::new(StubPyBackend));
        r
    }

    pub fn register(&mut self, backend: Arc<dyn TranspileBackend>) {
        self.backends.insert(backend.target_id().to_string(), backend);
    }

    pub fn get(&self, target: &str) -> Result<Arc<dyn TranspileBackend>, TranspileError> {
        if target == TARGET_PYTHON_BPY {
            return Err(err(
                "python_bpy backend not implemented until Phase 0.4; use stub_py",
            ));
        }
        self.backends
            .get(target)
            .cloned()
            .ok_or_else(|| err(format!("unknown transpile target {target}")))
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new_default()
    }
}

#[derive(Debug, Clone)]
pub struct TranspileRequest<'a> {
    pub graph: &'a VplGraph,
    pub proj: &'a VplProject,
    pub targets: Vec<String>,
}

pub fn collect_method_subgraphs(graph: &VplGraph) -> Result<Vec<MethodSubgraph>, TranspileError> {
    let mut out = Vec::new();
    for node in &graph.nodes {
        let Some(ir_val) = &node.ir else {
            continue;
        };
        let ir: NodeIr = serde_json::from_value(ir_val.clone()).map_err(|e| err(e.to_string()))?;
        for m in ir.methods {
            out.push(MethodSubgraph {
                node_id: node.node_id.clone(),
                method_id: m.method_id.clone(),
                subgraph_id: m.subgraph_id.clone(),
                body_ops: m.body.clone(),
            });
        }
    }
    out.sort_by(|a, b| {
        (&a.node_id, &a.subgraph_id, &a.method_id).cmp(&(
            &b.node_id,
            &b.subgraph_id,
            &b.method_id,
        ))
    });
    Ok(out)
}

pub fn prepare_graph(graph: &mut VplGraph) -> Result<Vec<MethodSubgraph>, TranspileError> {
    normalize_graph_ir(graph)?;
    sync_graph_from_ir(graph)?;
    collect_method_subgraphs(graph)
}

pub fn transpile_project(
    graph: &VplGraph,
    proj: &VplProject,
    targets: &[&str],
) -> Result<Vec<TranspileOutput>, TranspileError> {
    let registry = Registry::default();
    let mut graph = graph.clone();
    let subgraphs = prepare_graph(&mut graph)?;

    let run_targets: Vec<String> = if targets.is_empty() {
        if proj.target_bindings.is_empty() {
            vec![TARGET_UNIVERSAL_IR.to_string(), TARGET_STUB_PY.to_string()]
        } else {
            let mut t = vec![TARGET_UNIVERSAL_IR.to_string()];
            for b in &proj.target_bindings {
                if let Some(app) = &b.application {
                    if let Some(tt) = &app.transpile_target {
                        if !t.contains(tt) {
                            t.push(tt.clone());
                        }
                    }
                }
            }
            t
        }
    } else {
        targets.iter().map(|s| (*s).to_string()).collect()
    };

    let mut outputs = Vec::new();
    for target in run_targets {
        let backend = registry.get(&target)?;
        outputs.push(backend.emit(&graph, proj, &subgraphs)?);
    }
    Ok(outputs)
}

pub fn transpile_project_paths(
    proj_path: &std::path::Path,
    targets: &[&str],
) -> Result<Vec<TranspileOutput>, TranspileError> {
    let proj = load_vplproj(proj_path).map_err(|e| err(e.to_string()))?;
    let graph_path = proj_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join(&proj.vpl_graph_file);
    let graph = load_vpl(&graph_path).map_err(|e| err(e.to_string()))?;
    transpile_project(&graph, &proj, targets)
}