use atomic_ir::{blender_smoke::{blender_smoke_graph, blender_smoke_project}, sync_graph_from_ir};
use atomic_transpile::{transpile_project, TARGET_PYTHON_BPY};

#[test]
fn blender_smoke_python_bpy_golden() {
    let mut graph = blender_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    let proj = blender_smoke_project();
    let outputs = transpile_project(&graph, &proj, &[TARGET_PYTHON_BPY]).unwrap();
    let artifact = &outputs[0].artifacts[0];
    assert_eq!(artifact.path, "blender_smoke_behavior.py");
    assert!(artifact.content.contains("_atomic_on_tick"));
    assert!(artifact.content.contains("_atomic_apply_uniform_ping_pong_scale"));
    assert!(artifact.content.contains("atomic_register_tick"));

    let golden =
        include_str!("../../../tests/golden/blender_smoke_behavior.py");
    assert_eq!(
        normalize_lf(&artifact.content),
        normalize_lf(golden),
        "regenerate with: cargo run -p atomic-cli --release -- transpile devlog/samples/blender_smoke.3vplproj --target python_bpy --out-dir tests/golden"
    );
}

fn normalize_lf(s: &str) -> String {
    s.replace("\r\n", "\n")
}