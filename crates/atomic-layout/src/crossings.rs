use atomic_graph::{EdgeKind, VplEdge, VplGraph};
use std::collections::HashMap;

/// Plan-view segment crossing count for intra-cluster edges (exec weighted lower).
pub fn crossing_score(graph: &VplGraph, positions: &HashMap<String, [f32; 3]>) -> u32 {
    let node_set: std::collections::HashSet<_> = graph.nodes.iter().map(|n| n.node_id.as_str()).collect();
    let mut edges: Vec<&VplEdge> = graph
        .edges
        .iter()
        .filter(|e| {
            node_set.contains(e.from.node_id.as_str()) && node_set.contains(e.to.node_id.as_str())
        })
        .collect();
    edges.sort_by(|a, b| {
        a.from
            .node_id
            .cmp(&b.from.node_id)
            .then_with(|| a.to.node_id.cmp(&b.to.node_id))
    });

    let mut score = 0u32;
    for i in 0..edges.len() {
        for j in (i + 1)..edges.len() {
            let w = edge_weight(edges[i].edge_kind) * edge_weight(edges[j].edge_kind);
            if segments_cross_xz(positions, edges[i], edges[j]) {
                score += w;
            }
        }
    }
    score
}

fn edge_weight(kind: EdgeKind) -> u32 {
    match kind {
        EdgeKind::Data => 2,
        EdgeKind::Exec => 1,
    }
}

fn segments_cross_xz(positions: &HashMap<String, [f32; 3]>, a: &VplEdge, b: &VplEdge) -> bool {
    let Some(p0) = positions.get(&a.from.node_id) else {
        return false;
    };
    let Some(p1) = positions.get(&a.to.node_id) else {
        return false;
    };
    let Some(q0) = positions.get(&b.from.node_id) else {
        return false;
    };
    let Some(q1) = positions.get(&b.to.node_id) else {
        return false;
    };
    segment_intersect_2d([p0[0], p0[2]], [p1[0], p1[2]], [q0[0], q0[2]], [q1[0], q1[2]])
}

fn segment_intersect_2d(a0: [f32; 2], a1: [f32; 2], b0: [f32; 2], b1: [f32; 2]) -> bool {
    fn orient(p: [f32; 2], q: [f32; 2], r: [f32; 2]) -> f32 {
        (q[1] - p[1]) * (r[0] - q[0]) - (q[0] - p[0]) * (r[1] - q[1])
    }
    let o1 = orient(a0, a1, b0);
    let o2 = orient(a0, a1, b1);
    let o3 = orient(b0, b1, a0);
    let o4 = orient(b0, b1, a1);
    if o1 == 0.0 && o2 == 0.0 && o3 == 0.0 && o4 == 0.0 {
        return false;
    }
    o1.signum() != o2.signum() && o3.signum() != o4.signum()
}