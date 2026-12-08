use crate::model::*;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("{0}")]
    Msg(String),
}

type Result<T> = std::result::Result<T, ValidationError>;

fn err(msg: impl Into<String>) -> ValidationError {
    ValidationError::Msg(msg.into())
}

pub fn validate_vpl(graph: &VplGraph) -> Result<()> {
    if graph.graph_version.is_empty() {
        return Err(err("graph_version is required"));
    }
    if graph.id.is_empty() {
        return Err(err("id is required"));
    }

    let mut node_ids = HashSet::new();
    let mut symbol_ids = HashSet::new();
    let enforce_class_unique = graph.graph_version.starts_with("0.3");
    for node in &graph.nodes {
        if !node_ids.insert(node.node_id.as_str()) {
            return Err(err(format!("duplicate node_id {}", node.node_id)));
        }
        if enforce_class_unique && !symbol_ids.insert(node.symbol_id.as_str()) {
            return Err(err(format!(
                "duplicate symbol_id {} (one node per class file)",
                node.symbol_id
            )));
        }
        if enforce_class_unique && node.runtime_multiplicity < 1 {
            return Err(err(format!(
                "node {} runtime_multiplicity must be >= 1",
                node.node_id
            )));
        }
        validate_node(node)?;
    }

    let port_map = build_port_map(graph);
    for edge in &graph.edges {
        validate_edge(edge, &port_map)?;
    }

    Ok(())
}

pub fn validate_vplproj(proj: &VplProject) -> Result<()> {
    if proj.project_version.is_empty() {
        return Err(err("project_version is required"));
    }
    if proj.vpl_graph_file.is_empty() {
        return Err(err("vpl_graph_file is required"));
    }
    let mut binding_ids = HashSet::new();
    for b in &proj.target_bindings {
        if !binding_ids.insert(b.binding_id.as_str()) {
            return Err(err(format!("duplicate binding_id {}", b.binding_id)));
        }
    }
    Ok(())
}

fn validate_node(node: &VplNode) -> Result<()> {
    if node.symbol_id.is_empty() {
        return Err(err(format!("node {} missing symbol_id", node.node_id)));
    }
    if node.instance_frame != INSTANCE_FRAME_HULL_V1 {
        return Err(err(format!(
            "node {} instance_frame must be {}",
            node.node_id, INSTANCE_FRAME_HULL_V1
        )));
    }
    if node.glyph_ref.cache_key.is_empty() || node.glyph_ref.glb.is_empty() {
        return Err(err(format!("node {} invalid glyph_ref", node.node_id)));
    }

    let mut port_ids = HashSet::new();
    let mut ports_by_id: HashMap<&str, &PortEntry> = HashMap::new();
    for port in &node.port_manifest {
        if !port_ids.insert(port.port_id.as_str()) {
            return Err(err(format!(
                "node {} duplicate port_id {}",
                node.node_id, port.port_id
            )));
        }
        validate_port_placement(node.node_id.as_str(), port)?;
        ports_by_id.insert(port.port_id.as_str(), port);
    }

    for port in &node.port_manifest {
        if let Some(paired) = &port.paired_port_id {
            let invoke = ports_by_id.get(paired.as_str()).ok_or_else(|| {
                err(format!(
                    "node {} port {} paired_port_id references unknown {}",
                    node.node_id, port.port_id, paired
                ))
            })?;
            if port.role != PortRole::MethodReturnOut || invoke.role != PortRole::MethodInvokeIn {
                return Err(err(format!(
                    "node {} port {} paired_port_id must reference method_invoke_in",
                    node.node_id, port.port_id
                )));
            }
        }
        if port.role == PortRole::MethodReturnOut && port.paired_port_id.is_none() {
            return Err(err(format!(
                "node {} port {} method_return_out requires paired_port_id",
                node.node_id, port.port_id
            )));
        }
        if let Some(invoke_id) = &port.invoke_port_id {
            let invoke = ports_by_id.get(invoke_id.as_str()).ok_or_else(|| {
                err(format!(
                    "node {} port {} invoke_port_id references unknown {}",
                    node.node_id, port.port_id, invoke_id
                ))
            })?;
            if invoke.role != PortRole::MethodInvokeIn {
                return Err(err(format!(
                    "node {} port {} invoke_port_id must reference method_invoke_in",
                    node.node_id, port.port_id
                )));
            }
            if port.role != PortRole::MethodSideOut {
                return Err(err(format!(
                    "node {} port {} invoke_port_id only valid for method_side_out",
                    node.node_id, port.port_id
                )));
            }
        }
        if port.role == PortRole::MethodSideOut && port.invoke_port_id.is_none() {
            return Err(err(format!(
                "node {} port {} method_side_out requires invoke_port_id",
                node.node_id, port.port_id
            )));
        }
    }

    Ok(())
}

fn validate_port_placement(node_id: &str, port: &PortEntry) -> Result<()> {
    let (pole, ring, direction) = port.role.expected_placement();
    if port.pole != pole || port.ring != ring || port.direction != direction {
        return Err(err(format!(
            "node {node_id} port {} role {:?} conflicts with pole/ring/direction (expected {:?}/{:?}/{:?}, got {:?}/{:?}/{:?})",
            port.port_id,
            port.role,
            pole,
            ring,
            direction,
            port.pole,
            port.ring,
            port.direction
        )));
    }
    match port.role {
        PortRole::MethodInvokeIn | PortRole::MethodReturnOut | PortRole::MethodSideOut => {}
        PortRole::PropertySetIn
        | PortRole::PropertyGetOut
        | PortRole::ExecIn
        | PortRole::ExecOut => {
            if port.paired_port_id.is_some() {
                return Err(err(format!(
                    "node {node_id} port {} must not set paired_port_id for role {:?}",
                    port.port_id, port.role
                )));
            }
        }
    }
    Ok(())
}

fn build_port_map(graph: &VplGraph) -> HashMap<(String, String), PortRole> {
    let mut map = HashMap::new();
    for node in &graph.nodes {
        for port in &node.port_manifest {
            map.insert(
                (node.node_id.clone(), port.port_id.clone()),
                port.role,
            );
        }
    }
    map
}

fn validate_edge(
    edge: &VplEdge,
    port_map: &HashMap<(String, String), PortRole>,
) -> Result<()> {
    let from_role = port_map
        .get(&(edge.from.node_id.clone(), edge.from.port_id.clone()))
        .ok_or_else(|| {
            err(format!(
                "edge from {}/{} unknown port",
                edge.from.node_id, edge.from.port_id
            ))
        })?;
    let to_role = port_map
        .get(&(edge.to.node_id.clone(), edge.to.port_id.clone()))
        .ok_or_else(|| {
            err(format!(
                "edge to {}/{} unknown port",
                edge.to.node_id, edge.to.port_id
            ))
        })?;

    match edge.edge_kind {
        EdgeKind::Exec => {
            if !matches!((*from_role, *to_role), (PortRole::ExecOut, PortRole::ExecIn)) {
                return Err(err(format!(
                    "exec edge {}/{} -> {}/{} must connect exec_out to exec_in",
                    edge.from.node_id, edge.from.port_id, edge.to.node_id, edge.to.port_id
                )));
            }
        }
        EdgeKind::Data => {
            if !from_role.direction_out() || !to_role.direction_in() {
                return Err(err(format!(
                    "data edge must connect out -> in ({} -> {})",
                    edge.from.port_id, edge.to.port_id
                )));
            }
            if matches!(*from_role, PortRole::ExecIn | PortRole::ExecOut)
                || matches!(*to_role, PortRole::ExecIn | PortRole::ExecOut)
            {
                return Err(err("data edge cannot use exec ports"));
            }
        }
    }
    Ok(())
}

trait PortDirection {
    fn direction_out(self) -> bool;
    fn direction_in(self) -> bool;
}

impl PortDirection for PortRole {
    fn direction_out(self) -> bool {
        matches!(
            self,
            PortRole::PropertyGetOut
                | PortRole::MethodReturnOut
                | PortRole::MethodSideOut
                | PortRole::ExecOut
        )
    }

    fn direction_in(self) -> bool {
        matches!(
            self,
            PortRole::PropertySetIn | PortRole::MethodInvokeIn | PortRole::ExecIn
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::empty_graph;

    #[test]
    fn empty_graph_validates() {
        validate_vpl(&empty_graph("test")).unwrap();
    }
}