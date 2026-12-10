use atomic_graph::{TargetBinding, VplGraph};
use atomic_layout::{ClusterLayoutSnapshot, SplineThread};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub graph: VplGraph,
    pub layout: ClusterLayoutSnapshot,
    pub splines: Vec<SplineThread>,
    pub bindings: Vec<TargetBinding>,
    pub pulse_tick: u64,
    pub pulse_exec_nodes: Vec<String>,
}

impl GraphSnapshot {
    pub fn binding_status(&self, binding_id: &str) -> BindingStatus {
        if self
            .bindings
            .iter()
            .any(|b| b.binding_id == binding_id)
        {
            BindingStatus::Disconnected
        } else {
            BindingStatus::Disconnected
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingStatus {
    Disconnected,
    Connected,
}