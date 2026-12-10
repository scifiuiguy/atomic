use crate::glb_mesh::GlbMesh;
use crate::hull_v1::build_hull_v1;
use anyhow::{Context, Result};
use atomic_graph::{load_project_bundle, VplGraph};
use atomic_layout::{apply_layout_to_graph, layout_cluster, LayoutApplyOptions};
use atomic_glyphs::{generate_glyph, resolve_forma_bin, GlyphCache, GlyphStyle, CachePaths};
use std::collections::HashMap;
use std::path::Path;

pub struct GraphInstance {
    pub core: GlbMesh,
    pub hull: crate::hull_v1::HullFrame,
    pub offset: [f32; 3],
}

pub struct GraphScene {
    pub instances: Vec<GraphInstance>,
    /// Inter-node splines (cluster LOD). Empty in static devlog capture — wires appear when animating or zoomed inside the hull.
    pub edge_lines: Vec<([f32; 3], [f32; 3])>,
}

pub fn load_graph_scene(project_path: &Path) -> Result<GraphScene> {
    let mut bundle = load_project_bundle(project_path).context("project")?;
    ensure_layout(&mut bundle.graph);
    let cache = GlyphCache::new(CachePaths::from_env());
    let forma = resolve_forma_bin();

    let mut instances = Vec::new();
    for node in &bundle.graph.nodes {
        let out = generate_glyph(
            &node.symbol_id,
            &GlyphStyle::default(),
            &cache,
            &forma,
            true,
        )?;
        let core = crate::glb_mesh::load_glb(&out.glb_path)?;
        let hull = build_hull_v1(node);
        let offset = node
            .layout_hint
            .as_ref()
            .map(|h| h.position)
            .unwrap_or([0.0, 0.0, 0.0]);
        instances.push(GraphInstance {
            core,
            hull,
            offset,
        });
    }

    Ok(GraphScene {
        instances,
        edge_lines: Vec::new(),
    })
}

fn ensure_layout(graph: &mut VplGraph) {
    let needs = graph.nodes.iter().any(|n| n.layout_hint.is_none());
    if needs {
        let snap = layout_cluster(graph);
        apply_layout_to_graph(graph, &snap, &LayoutApplyOptions::default());
    }
}

#[allow(dead_code)]
fn edge_splines_for_runtime(graph: &VplGraph, instances: &[GraphInstance]) -> Vec<([f32; 3], [f32; 3])> {
    let mut pos = HashMap::new();
    for (n, inst) in graph.nodes.iter().zip(instances.iter()) {
        pos.insert(n.node_id.as_str(), inst.offset);
    }
    let mut lines = Vec::new();
    for e in &graph.edges {
        let Some(a) = pos.get(e.from.node_id.as_str()) else {
            continue;
        };
        let Some(b) = pos.get(e.to.node_id.as_str()) else {
            continue;
        };
        if e.from.node_id == e.to.node_id {
            continue;
        }
        lines.push(([
            a[0],
            a[1] - crate::hull_v1::HULL_HALF_H,
            a[2],
        ], [
            b[0],
            b[1] + crate::hull_v1::HULL_HALF_H,
            b[2],
        ]));
    }
    lines
}
