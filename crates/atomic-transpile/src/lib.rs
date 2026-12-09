//! Transpiler registry and backends (Phase 0.3–0.4).

mod catalog;
mod python_bpy;
mod registry;
mod stub_py;
mod tick_plan;
mod universal_ir;

pub use registry::{
    transpile_project, transpile_project_paths, Registry, TranspileError, TranspileOutput,
    TranspileRequest,
};
pub use python_bpy::PythonBpyBackend;
pub use stub_py::StubPyBackend;
pub use universal_ir::UniversalIrBackend;

pub const TARGET_UNIVERSAL_IR: &str = "universal_ir";
pub const TARGET_STUB_PY: &str = "stub_py";
pub const TARGET_PYTHON_BPY: &str = "python_bpy";