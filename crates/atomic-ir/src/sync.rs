use atomic_graph::{
    EdgeKind, PortEndpoint, PortEntry, PortRole, TypeRef, VplEdge, VplGraph, VplNode,
};
use crate::node_ir::{NodeIr, WireKind};
use crate::ops::IrOp;
use crate::width::type_ref_for;
use crate::{validate_graph_ir, validate_node_ir, IrError};

/// Rebuild `port_manifest`, `edges`, and `runtime_multiplicity` from each node's `ir`.
pub fn sync_graph_from_ir(graph: &mut VplGraph) -> Result<(), IrError> {
    validate_graph_ir(graph)?;

    let mut all_edges: Vec<VplEdge> = Vec::new();

    for node in &mut graph.nodes {
        let Some(ir_val) = node.ir.clone() else {
            continue;
        };
        let ir: NodeIr = serde_json::from_value(ir_val).map_err(|e| IrError::Msg(e.to_string()))?;
        node.runtime_multiplicity = ir.runtime_multiplicity;
        node.port_manifest = ports_from_ir(&ir);
        if node.host_binding.is_none() {
            for m in &ir.methods {
                for op in &m.body {
                    if let IrOp::CallMethod { binding_id: Some(b), .. } = op {
                        node.host_binding = Some(atomic_graph::HostBinding {
                            binding_id: b.clone(),
                        });
                        break;
                    }
                }
            }
        }

        for w in &ir.outbound_wires {
            let kind = match w.edge_kind {
                WireKind::Data => EdgeKind::Data,
                WireKind::Exec => EdgeKind::Exec,
            };
            all_edges.push(VplEdge {
                from: PortEndpoint {
                    node_id: node.node_id.clone(),
                    port_id: w.from_port_id.clone(),
                },
                to: PortEndpoint {
                    node_id: w.to_node_id.clone(),
                    port_id: w.to_port_id.clone(),
                },
                edge_kind: kind,
            });
        }
        for w in &ir.exec_outbound {
            all_edges.push(VplEdge {
                from: PortEndpoint {
                    node_id: node.node_id.clone(),
                    port_id: w.from_port_id.clone(),
                },
                to: PortEndpoint {
                    node_id: w.to_node_id.clone(),
                    port_id: w.to_port_id.clone(),
                },
                edge_kind: EdgeKind::Exec,
            });
        }
    }

    ensure_exec_ports(graph);
    graph.edges = all_edges;
    Ok(())
}

fn ensure_exec_ports(graph: &mut VplGraph) {
    for node in &mut graph.nodes {
        let has_exec_in = node
            .port_manifest
            .iter()
            .any(|p| p.role == PortRole::ExecIn);
        let has_exec_out = node
            .port_manifest
            .iter()
            .any(|p| p.role == PortRole::ExecOut);
        if !has_exec_in {
            node.port_manifest.push(port(
                format!("{}_exec_in", node.node_id),
                PortRole::ExecIn,
                TypeRef::Exec,
                "exec".to_string(),
                None,
                None,
            ));
        }
        if !has_exec_out {
            node.port_manifest.push(port(
                format!("{}_exec_out", node.node_id),
                PortRole::ExecOut,
                TypeRef::Exec,
                "exec".to_string(),
                None,
                None,
            ));
        }
    }
}

fn ports_from_ir(ir: &NodeIr) -> Vec<PortEntry> {
    let mut ports = Vec::new();
    for prop in &ir.properties {
        if let Some(pid) = &prop.setter_port_id {
            ports.push(port(
                pid.clone(),
                PortRole::PropertySetIn,
                type_ref_for(prop.value_type),
                prop.member_id.clone(),
                None,
                None,
            ));
        }
        if let Some(pid) = &prop.getter_port_id {
            ports.push(port(
                pid.clone(),
                PortRole::PropertyGetOut,
                type_ref_for(prop.value_type),
                prop.member_id.clone(),
                None,
                None,
            ));
        }
    }
    for method in &ir.methods {
        ports.push(port(
            method.invoke_port_id.clone(),
            PortRole::MethodInvokeIn,
            TypeRef::Void,
            method.method_id.clone(),
            None,
            None,
        ));
        if let Some(ret) = &method.return_port_id {
            ports.push(port(
                ret.clone(),
                PortRole::MethodReturnOut,
                type_ref_for(method.return_type),
                method.method_id.clone(),
                Some(method.invoke_port_id.clone()),
                None,
            ));
        }
        for side in &method.side_ports {
            ports.push(port(
                side.port_id.clone(),
                PortRole::MethodSideOut,
                type_ref_for(side.value_type),
                side.member_id.clone(),
                None,
                Some(method.invoke_port_id.clone()),
            ));
        }
    }
    ports
}

fn port(
    port_id: String,
    role: PortRole,
    type_ref: TypeRef,
    member_id: String,
    paired: Option<String>,
    invoke: Option<String>,
) -> PortEntry {
    let (pole, ring, direction) = role.expected_placement();
    PortEntry {
        port_id,
        role,
        pole,
        ring,
        direction,
        type_ref,
        member_id,
        paired_port_id: paired,
        invoke_port_id: invoke,
    }
}

/// Attach `NodeIr` as JSON on a node and set runtime multiplicity on the struct field.
pub fn apply_node_ir(node: &mut VplNode, ir: &NodeIr) -> Result<(), IrError> {
    validate_node_ir(ir)?;
    node.runtime_multiplicity = ir.runtime_multiplicity;
    node.ir = Some(serde_json::to_value(ir).map_err(|e| IrError::Msg(e.to_string()))?);
    Ok(())
}