use atomic_graph::validate_vpl;
use atomic_ir::{blender_smoke::blender_smoke_graph, sync_graph_from_ir};

#[test]
fn blender_smoke_sync_validates() {
    let mut graph = blender_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    validate_vpl(&graph).unwrap();
    assert_eq!(graph.nodes.len(), 6);
    assert!(graph.edges.iter().any(|e| e.edge_kind == atomic_graph::EdgeKind::Exec));
}