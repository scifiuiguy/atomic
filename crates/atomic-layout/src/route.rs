use atomic_graph::VplEdge;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplineThread {
    pub edge: VplEdge,
    pub waypoints: Vec<[f32; 3]>,
}

/// Downward spine-first routing between hulls (simplified center lane + detour).
pub fn spline_route(
    edge: &VplEdge,
    positions: &HashMap<String, [f32; 3]>,
    spine_x: f32,
) -> Option<SplineThread> {
    let from = positions.get(&edge.from.node_id)?;
    let to = positions.get(&edge.to.node_id)?;
    if to[1] > from[1] {
        return None;
    }
    let mid_y = 0.5 * (from[1] + to[1]);
    let spine = [spine_x, mid_y, 0.5 * (from[2] + to[2])];
    let mut waypoints = vec![*from, spine, *to];
  // Detour if spine blocked by destination hull (crude bbox).
    let dest_radius = 0.18;
    if (spine[0] - to[0]).abs() < dest_radius && (spine[1] - to[1]).abs() < dest_radius {
        let detour = [to[0] + dest_radius * 1.2, mid_y, to[2]];
        waypoints = vec![*from, detour, *to];
    }
    Some(SplineThread {
        edge: edge.clone(),
        waypoints,
    })
}
