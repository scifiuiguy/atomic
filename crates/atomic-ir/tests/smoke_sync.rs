use atomic_graph::validate_vpl;
use atomic_ir::{smoke::ir_smoke_graph, sync_graph_from_ir};

#[test]
fn ir_smoke_sync_validates() {
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    assert!(!graph.edges.is_empty());
    assert_eq!(graph.nodes[0].runtime_multiplicity, 3);
    validate_vpl(&graph).unwrap();
}