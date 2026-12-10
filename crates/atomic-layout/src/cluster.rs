use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Four color-coded IO spheres (CLUSTER_LAYOUT gate B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClusterIoRole {
    ExternalInput,
    InternalInput,
    ExternalOutput,
    InternalOutput,
}

impl ClusterIoRole {
    pub fn all() -> [ClusterIoRole; 4] {
        [
            ClusterIoRole::ExternalInput,
            ClusterIoRole::InternalInput,
            ClusterIoRole::ExternalOutput,
            ClusterIoRole::InternalOutput,
        ]
    }

    /// Offset from cluster center in layout units (XZ plane, Y up).
    pub fn anchor_offset(self) -> [f32; 3] {
        use ClusterIoRole::*;
        match self {
            ExternalInput => [-0.55, 0.85, 0.0],
            InternalInput => [0.55, 0.85, 0.0],
            ExternalOutput => [-0.55, -0.85, 0.0],
            InternalOutput => [0.55, -0.85, 0.0],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FocusAnchor {
    pub cluster_id: String,
    pub world_position: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClusterLayoutSnapshot {
    pub cluster_id: String,
    pub layout_generation: u64,
    pub hull_positions: HashMap<String, [f32; 3]>,
    pub io_positions: HashMap<ClusterIoRole, [f32; 3]>,
    pub focus_anchor: FocusAnchor,
}