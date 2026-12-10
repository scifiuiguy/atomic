use atomic_graph::{LayoutHint, VplGraph};
use std::collections::HashMap;

use crate::cluster::{ClusterIoRole, ClusterLayoutSnapshot, FocusAnchor};
use crate::crossings::crossing_score;

const HULL_SPACING_X: f32 = 0.42;
const Y_STEP: f32 = 0.38;
const OPT_SWAP_ROUNDS: usize = 64;

#[derive(Debug, Clone, Default)]
pub struct LayoutApplyOptions {
    pub layout_generation: Option<u64>,
}

pub fn layout_generation_stamp(graph: &VplGraph) -> u64 {
    let mut h = 0u64;
    for n in &graph.nodes {
        h = h.wrapping_mul(31).wrapping_add(n.node_id.len() as u64);
        h = h.wrapping_mul(31).wrapping_add(graph.edges.len() as u64);
    }
    h.wrapping_add(0x0505_0000)
}

pub fn layout_cluster(graph: &VplGraph) -> ClusterLayoutSnapshot {
    let flow = flow_scores(graph);
    let mut tiers: Vec<(String, i32)> = flow.into_iter().collect();
    tiers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut positions: HashMap<String, [f32; 3]> = HashMap::new();
    let mut y_by_tier: HashMap<i32, f32> = HashMap::new();
    let mut x_index: HashMap<i32, i32> = HashMap::new();

    for (node_id, score) in &tiers {
        let y = *y_by_tier.entry(*score).or_insert(0.0);
        y_by_tier.insert(*score, y + Y_STEP);
        let idx = *x_index.entry(*score).or_insert(0);
        x_index.insert(*score, idx + 1);
        let x = (idx as f32 - 0.5) * HULL_SPACING_X;
        positions.insert(
            node_id.clone(),
            [x, *score as f32 * Y_STEP * 0.25 + y * 0.5 - 0.1, 0.0],
        );
    }

    optimize_crossings(graph, &mut positions);

    let mut io_positions = HashMap::new();
    for role in ClusterIoRole::all() {
        io_positions.insert(role, role.anchor_offset());
    }

    let center = cluster_center(&positions);
    let focus_anchor = FocusAnchor {
        cluster_id: graph.id.clone(),
        world_position: center,
    };

    ClusterLayoutSnapshot {
        cluster_id: graph.id.clone(),
        layout_generation: layout_generation_stamp(graph),
        hull_positions: positions,
        io_positions,
        focus_anchor,
    }
}

fn cluster_center(positions: &HashMap<String, [f32; 3]>) -> [f32; 3] {
    if positions.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    let mut sum = [0.0f32; 3];
    for p in positions.values() {
        for i in 0..3 {
            sum[i] += p[i];
        }
    }
    let n = positions.len() as f32;
    [sum[0] / n, sum[1] / n, sum[2] / n]
}

fn flow_scores(graph: &VplGraph) -> HashMap<String, i32> {
    let ids: std::collections::HashSet<_> = graph.nodes.iter().map(|n| n.node_id.as_str()).collect();
    let mut inputs: HashMap<String, i32> = HashMap::new();
    let mut outputs: HashMap<String, i32> = HashMap::new();
    for e in &graph.edges {
        if !ids.contains(e.from.node_id.as_str()) || !ids.contains(e.to.node_id.as_str()) {
            continue;
        }
        *outputs.entry(e.from.node_id.clone()).or_default() += 1;
        *inputs.entry(e.to.node_id.clone()).or_default() += 1;
    }
    let mut flow = HashMap::new();
    for n in &graph.nodes {
        let out = *outputs.get(&n.node_id).unwrap_or(&0);
        let inp = *inputs.get(&n.node_id).unwrap_or(&0);
        flow.insert(n.node_id.clone(), out - inp);
    }
    flow
}

fn optimize_crossings(graph: &VplGraph, positions: &mut HashMap<String, [f32; 3]>) {
    let mut ids: Vec<String> = positions.keys().cloned().collect();
    ids.sort();
    let mut best = crossing_score(graph, positions);
    for _ in 0..OPT_SWAP_ROUNDS {
        let mut improved = false;
        for i in 0..ids.len().saturating_sub(1) {
            let a = &ids[i];
            let b = &ids[i + 1];
            let ya = positions[a][1];
            let yb = positions[b][1];
            if (ya - yb).abs() > Y_STEP * 0.6 {
                continue;
            }
            let ax = positions[a][0];
            let bx = positions[b][0];
            positions.get_mut(a).unwrap()[0] = bx;
            positions.get_mut(b).unwrap()[0] = ax;
            let score = crossing_score(graph, positions);
            if score < best {
                best = score;
                improved = true;
            } else {
                positions.get_mut(a).unwrap()[0] = ax;
                positions.get_mut(b).unwrap()[0] = bx;
            }
        }
        if !improved {
            break;
        }
    }
    let _ = best;
}

pub fn apply_layout_to_graph(
    graph: &mut VplGraph,
    snapshot: &ClusterLayoutSnapshot,
    options: &LayoutApplyOptions,
) {
    for node in &mut graph.nodes {
        if let Some(pos) = snapshot.hull_positions.get(&node.node_id) {
            node.layout_hint = Some(LayoutHint { position: *pos });
        }
    }
    let gen = options
        .layout_generation
        .unwrap_or(snapshot.layout_generation);
    let meta = serde_json::json!({
        "layout_generation": gen,
        "focus_anchor": snapshot.focus_anchor,
        "cluster_io": snapshot.io_positions,
    });
    graph.metadata = Some(meta);
}