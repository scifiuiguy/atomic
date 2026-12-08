use atomic_graph::TypeRef;
use crate::types::IrType;

pub fn throughput_units(ty: IrType) -> u32 {
    match ty {
        IrType::Bool => 1,
        IrType::I32 | IrType::F32 => 4,
        IrType::String => 8,
        IrType::Ref | IrType::Object => 16,
        IrType::Void | IrType::Exec => 0,
    }
}

pub fn type_ref_for(ty: IrType) -> TypeRef {
    ty.to_type_ref()
}

pub fn throughput_units_for_type_ref(ty: TypeRef) -> u32 {
    match ty {
        TypeRef::Bool => 1,
        TypeRef::I32 | TypeRef::F32 => 4,
        TypeRef::String => 8,
        TypeRef::Object => 16,
        TypeRef::Void | TypeRef::Exec => 0,
    }
}

pub fn project_max_throughput_from_edges(
    graph: &atomic_graph::VplGraph,
) -> u32 {
    use atomic_graph::{EdgeKind, PortRole};
    let mut max = 1u32;
    let port_type = |node_id: &str, port_id: &str| -> u32 {
        let Some(node) = graph.nodes.iter().find(|n| n.node_id == node_id) else {
            return 0;
        };
        let Some(p) = node.port_manifest.iter().find(|p| p.port_id == port_id) else {
            return 0;
        };
        if p.role == PortRole::ExecIn || p.role == PortRole::ExecOut {
            return 0;
        }
        throughput_units_for_type_ref(p.type_ref)
    };
    for edge in &graph.edges {
        if edge.edge_kind == EdgeKind::Exec {
            continue;
        }
        let units = port_type(&edge.from.node_id, &edge.from.port_id)
            + port_type(&edge.to.node_id, &edge.to.port_id);
        max = max.max(units.max(1));
    }
    max
}