use anyhow::{bail, Context, Result};
use atomic_graph::{
    load_project_bundle, save_vpl, validate_vpl, ProjectBundle, VplEdge, VplGraph, VplNode,
};
use atomic_ir::sync_graph_from_ir;
use atomic_layout::{
    apply_layout_to_graph, layout_cluster, spline_route, LayoutApplyOptions,
};
use std::collections::HashMap;
use std::path::Path;

use crate::pulse::PulseSimulator;
use crate::snapshot::GraphSnapshot;

const UNDO_CAP: usize = 32;

pub struct EditorSession {
    bundle: ProjectBundle,
    undo: Vec<VplGraph>,
    redo: Vec<VplGraph>,
    pulse: PulseSimulator,
}

impl EditorSession {
    pub fn open(project_path: &Path) -> Result<Self> {
        let bundle = load_project_bundle(project_path).context("load project")?;
        Ok(Self {
            bundle,
            undo: Vec::new(),
            redo: Vec::new(),
            pulse: PulseSimulator::new(),
        })
    }

    pub fn project_path(&self) -> &Path {
        &self.bundle.proj_path
    }

    pub fn graph(&self) -> &VplGraph {
        &self.bundle.graph
    }

    pub fn graph_mut(&mut self) -> &mut VplGraph {
        &mut self.bundle.graph
    }

    /// One exec-pulse step. The desktop sim thread calls this; the renderer does not.
    pub fn tick_pulse(&mut self) {
        self.pulse.step(&self.bundle.graph);
    }

    /// Immutable view of the current graph, layout, and pulse. Does not advance the sim.
    pub fn capture_snapshot(&self) -> GraphSnapshot {
        let layout = layout_cluster(&self.bundle.graph);
        let spine_x = 0.0;
        let mut splines = Vec::new();
        for edge in &self.bundle.graph.edges {
            if let Some(thread) = spline_route(edge, &layout.hull_positions, spine_x) {
                splines.push(thread);
            }
        }
        GraphSnapshot {
            graph: self.bundle.graph.clone(),
            layout,
            splines,
            bindings: self.bundle.project.target_bindings.clone(),
            pulse_tick: self.pulse.tick(),
            pulse_exec_nodes: self.pulse.active_node_list(),
        }
    }

    pub fn snapshot(&mut self) -> GraphSnapshot {
        self.tick_pulse();
        self.capture_snapshot()
    }

    pub fn push_undo(&mut self) {
        let g = self.bundle.graph.clone();
        self.undo.push(g);
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo.pop() else {
            return false;
        };
        self.redo.push(self.bundle.graph.clone());
        self.bundle.graph = prev;
        self.pulse.reset();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(self.bundle.graph.clone());
        self.bundle.graph = next;
        self.pulse.reset();
        true
    }

    pub fn save(&mut self) -> Result<()> {
        validate_vpl(&self.bundle.graph).map_err(|e| anyhow::anyhow!(e.to_string()))?;
        save_vpl(&self.bundle.graph_path, &self.bundle.graph)?;
        Ok(())
    }

    pub fn layout_cluster(&mut self) -> Result<atomic_layout::ClusterLayoutSnapshot> {
        self.push_undo();
        let snap = layout_cluster(&self.bundle.graph);
        apply_layout_to_graph(
            &mut self.bundle.graph,
            &snap,
            &LayoutApplyOptions::default(),
        );
        Ok(snap)
    }

    pub fn apply_layout_positions(
        &mut self,
        hull_positions: HashMap<String, [f32; 3]>,
    ) -> Result<()> {
        self.push_undo();
        let mut snap = layout_cluster(&self.bundle.graph);
        snap.hull_positions = hull_positions;
        apply_layout_to_graph(
            &mut self.bundle.graph,
            &snap,
            &LayoutApplyOptions::default(),
        );
        Ok(())
    }

    pub fn add_node(&mut self, node: VplNode) -> Result<()> {
        if self
            .bundle
            .graph
            .nodes
            .iter()
            .any(|n| n.node_id == node.node_id)
        {
            bail!("duplicate node_id {}", node.node_id);
        }
        self.push_undo();
        let mut n = node;
        if n.ir.is_some() {
            let ir: atomic_ir::NodeIr = serde_json::from_value(n.ir.clone().unwrap())?;
            atomic_ir::apply_node_ir(&mut n, &ir)?;
        }
        self.bundle.graph.nodes.push(n);
        let _ = sync_graph_from_ir(&mut self.bundle.graph);
        Ok(())
    }

    pub fn connect_nodes(&mut self, edge: VplEdge) -> Result<()> {
        self.push_undo();
        if !self
            .bundle
            .graph
            .nodes
            .iter()
            .any(|n| n.node_id == edge.from.node_id)
            || !self
                .bundle
                .graph
                .nodes
                .iter()
                .any(|n| n.node_id == edge.to.node_id)
        {
            bail!("connect_nodes: unknown node endpoint");
        }
        self.bundle.graph.edges.push(edge);
        Ok(())
    }

    pub fn reset_pulse(&mut self) {
        self.pulse.reset();
    }

    pub fn run_pulse_steps(&mut self, steps: usize) {
        self.pulse.run_steps(&self.bundle.graph, steps);
    }
}