//! Cluster micro-layout per [`CLUSTER_LAYOUT.md`](../../../docs/CLUSTER_LAYOUT.md).

mod cluster;
mod crossings;
mod route;
mod solver;

pub use cluster::{ClusterIoRole, ClusterLayoutSnapshot, FocusAnchor};
pub use crossings::crossing_score;
pub use route::{SplineThread, spline_route};
pub use solver::{apply_layout_to_graph, layout_cluster, layout_generation_stamp, LayoutApplyOptions};