use atomic_graph::minimal_project;
use atomic_ir::{smoke::ir_smoke_graph, sync_graph_from_ir};
use atomic_transpile::{transpile_project, TARGET_STUB_PY};

#[test]
fn ir_smoke_stub_py_golden() {
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    let proj = minimal_project("ir_smoke.3vpl");
    let outputs = transpile_project(&graph, &proj, &[TARGET_STUB_PY]).unwrap();
    let artifact = &outputs[0].artifacts[0];
    assert!(artifact.content.contains("stub_py transpile"));
    assert!(artifact.content.contains("foreign_call(lab_blender, apply)"));
    assert!(artifact.content.contains("actuator_apply"));
    let map = artifact.line_map.as_ref().unwrap();
    assert!(map.iter().any(|e| e.op_id == "fc_apply"));
}