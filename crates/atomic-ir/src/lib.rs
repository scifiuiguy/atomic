//! Universal IR — agents edit `NodeIr` JSON on each graph node; sync rebuilds ports and edges.

mod node_ir;
mod normalize;
mod ops;
mod sync;
mod types;
mod validate;
mod width;

pub use node_ir::*;
pub use normalize::normalize_graph_ir;
pub use ops::*;
pub use sync::{apply_node_ir, sync_graph_from_ir};
pub use types::*;
pub use validate::{validate_node_ir, validate_graph_ir, IrError};
pub use width::{
    project_max_throughput_from_edges, throughput_units, throughput_units_for_type_ref, type_ref_for,
};

pub const IR_VERSION: &str = "0.3.0";

pub mod blender_smoke;
pub mod smoke;