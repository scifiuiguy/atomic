use atomic_graph::{EdgeKind, VplGraph};
use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Default)]
pub struct PulseSimulator {
    tick: u64,
    active: HashSet<String>,
}

impl PulseSimulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn step(&mut self, graph: &VplGraph) {
        if self.tick == 0 {
            for n in &graph.nodes {
                if n.port_manifest.iter().any(|p| {
                    p.direction == atomic_graph::Direction::In
                        && p.type_ref == atomic_graph::TypeRef::Exec
                }) {
                    if graph
                        .edges
                        .iter()
                        .filter(|e| e.edge_kind == EdgeKind::Exec && e.to.node_id == n.node_id)
                        .count()
                        == 0
                    {
                        self.active.insert(n.node_id.clone());
                    }
                }
            }
        }
        let mut next = HashSet::new();
        for edge in &graph.edges {
            if edge.edge_kind != EdgeKind::Exec {
                continue;
            }
            if self.active.contains(&edge.from.node_id) {
                next.insert(edge.to.node_id.clone());
            }
        }
        self.active = next;
        self.tick += 1;
    }

    pub fn active_node_list(&self) -> Vec<String> {
        let mut v: Vec<_> = self.active.iter().cloned().collect();
        v.sort();
        v
    }

    pub fn reset(&mut self) {
        self.tick = 0;
        self.active.clear();
    }

    pub fn run_steps(&mut self, graph: &VplGraph, steps: usize) {
        for _ in 0..steps {
            self.step(graph);
        }
    }

    pub fn bfs_exec_order(graph: &VplGraph) -> Vec<String> {
        let mut roots = Vec::new();
        for n in &graph.nodes {
            let has_exec_in = graph.edges.iter().any(|e| {
                e.edge_kind == EdgeKind::Exec && e.to.node_id == n.node_id
            });
            if !has_exec_in
                && n.port_manifest
                    .iter()
                    .any(|p| p.type_ref == atomic_graph::TypeRef::Exec)
            {
                roots.push(n.node_id.clone());
            }
        }
        let mut order = Vec::new();
        let mut queue = VecDeque::from(roots);
        let mut seen = HashSet::new();
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            order.push(id.clone());
            for e in &graph.edges {
                if e.edge_kind == EdgeKind::Exec && e.from.node_id == id {
                    queue.push_back(e.to.node_id.clone());
                }
            }
        }
        order
    }
}