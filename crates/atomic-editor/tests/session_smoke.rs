use atomic_editor::EditorSession;
use atomic_graph::{load_vpl, save_vpl};
use atomic_ir::smoke::ir_smoke_graph;
use atomic_ir::sync_graph_from_ir;
use tempfile::TempDir;

#[test]
fn layout_cluster_writes_hints() {
    let dir = TempDir::new().unwrap();
    let graph_path = dir.path().join("t.3vpl");
    let proj_path = dir.path().join("t.3vplproj");
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    save_vpl(&graph_path, &graph).unwrap();
    std::fs::write(
        &proj_path,
        format!(r#"{{"project_version":"0.3.0","vpl_graph_file":"{}"}}"#, "t.3vpl"),
    )
    .unwrap();

    let mut session = EditorSession::open(&proj_path).unwrap();
    let before = session.capture_snapshot().pulse_tick;
    session.tick_pulse();
    let after = session.capture_snapshot().pulse_tick;
    assert!(after > before);
    session.layout_cluster().unwrap();
    session.save().unwrap();
    let g = load_vpl(&graph_path).unwrap();
    assert!(g.nodes.iter().all(|n| n.layout_hint.is_some()));
}