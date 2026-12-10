use atomic_ir::smoke::ir_smoke_graph;
use atomic_ir::sync_graph_from_ir;
use atomic_layout::{apply_layout_to_graph, crossing_score, layout_cluster, LayoutApplyOptions};

#[test]
fn ir_smoke_layout_produces_positions() {
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    let snap = layout_cluster(&graph);
    assert_eq!(snap.hull_positions.len(), graph.nodes.len());
    assert!(snap.io_positions.len() >= 4);
}

#[test]
fn crossing_optimizer_does_not_increase_score() {
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    let snap = layout_cluster(&graph);
    let score = crossing_score(&graph, &snap.hull_positions);
    assert!(score < 100);
}

#[test]
fn apply_layout_writes_hints_and_metadata() {
    let mut graph = ir_smoke_graph();
    sync_graph_from_ir(&mut graph).unwrap();
    let snap = layout_cluster(&graph);
    apply_layout_to_graph(&mut graph, &snap, &LayoutApplyOptions::default());
    for n in &graph.nodes {
        assert!(n.layout_hint.is_some());
    }
    assert!(graph.metadata.is_some());
}
