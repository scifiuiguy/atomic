//! `ir_smoke` fixture — IR-first; ports/edges come from `sync_graph_from_ir`.

use atomic_graph::{glyph_ref_relative_paths, VplGraph, VplNode, INSTANCE_FRAME_HULL_V1};
use atomic_glyphs::{cache_key, GlyphStyle};
use crate::node_ir::{MethodIr, NodeIr, PropertyIr, WireIr};
use crate::ops::{IrOp, ParamIr};
use crate::types::IrType;
use crate::{apply_node_ir, IR_VERSION};

pub fn ir_smoke_graph() -> VplGraph {
    let mut graph = VplGraph {
        graph_version: "0.3.0".to_string(),
        id: "ir_smoke".to_string(),
        nodes: vec![sensor_node(), actuator_node()],
        edges: Vec::new(),
        dialect: Some("universal_ir".to_string()),
        metadata: None,
    };

    for node in &mut graph.nodes {
        let ir: NodeIr = serde_json::from_value(node.ir.clone().unwrap()).unwrap();
        apply_node_ir(node, &ir).unwrap();
    }
    graph
}

fn glyph(symbol: &str) -> atomic_graph::GlyphRef {
    let key = cache_key(symbol, &GlyphStyle::default());
    glyph_ref_relative_paths(&key)
}

fn sensor_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 3,
        properties: vec![PropertyIr {
            member_id: "reading".to_string(),
            value_type: IrType::F32,
            setter_port_id: None,
            getter_port_id: Some("sensor_read_out".to_string()),
        }],
        methods: Vec::new(),
        outbound_wires: vec![WireIr {
            from_port_id: "sensor_read_out".to_string(),
            to_node_id: "actuator".to_string(),
            to_port_id: "actuator_target_in".to_string(),
            edge_kind: crate::node_ir::WireKind::Data,
        }],
        exec_outbound: Vec::new(),
    };
    VplNode {
        node_id: "sensor".to_string(),
        symbol_id: "IrSmokeSensor".to_string(),
        glyph_ref: glyph("IrSmokeSensor"),
        instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
        port_manifest: Vec::new(),
        host_binding: None,
        ir: Some(serde_json::to_value(&ir).unwrap()),
        runtime_multiplicity: ir.runtime_multiplicity,
        layout_hint: None,
    }
}

fn actuator_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: vec![PropertyIr {
            member_id: "target".to_string(),
            value_type: IrType::F32,
            setter_port_id: Some("actuator_target_in".to_string()),
            getter_port_id: None,
        }],
        methods: vec![MethodIr {
            method_id: "apply".to_string(),
            subgraph_id: "actuator_apply".to_string(),
            invoke_port_id: "actuator_apply_in".to_string(),
            return_port_id: Some("actuator_apply_out".to_string()),
            return_type: IrType::F32,
            params: vec![ParamIr {
                name: "scale".to_string(),
                ty: IrType::F32,
            }],
            side_ports: Vec::new(),
            body: vec![
                IrOp::ForeignCall {
                    op_id: "fc_apply".to_string(),
                    binding_id: "lab_blender".to_string(),
                    api_symbol: "apply".to_string(),
                    args: vec!["scale".to_string()],
                    results: vec!["result".to_string()],
                },
                IrOp::Return {
                    op_id: "ret1".to_string(),
                    value: Some("result".to_string()),
                },
            ],
        }],
        outbound_wires: Vec::new(),
        exec_outbound: Vec::new(),
    };
    VplNode {
        node_id: "actuator".to_string(),
        symbol_id: "IrSmokeActuator".to_string(),
        glyph_ref: glyph("IrSmokeActuator"),
        instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
        port_manifest: Vec::new(),
        host_binding: Some(atomic_graph::HostBinding {
            binding_id: "lab_blender".to_string(),
        }),
        ir: Some(serde_json::to_value(&ir).unwrap()),
        runtime_multiplicity: ir.runtime_multiplicity,
        layout_hint: None,
    }
}

pub fn ir_smoke_project() -> atomic_graph::VplProject {
    use atomic_graph::{ApplicationBinding, TargetBinding, VplProject};
    VplProject {
        project_version: "1.0".to_string(),
        vpl_graph_file: "ir_smoke.3vpl".to_string(),
        language_mode: Some("universal_ir".to_string()),
        target_bindings: vec![TargetBinding {
            binding_id: "lab_blender".to_string(),
            host_vm: Some("WinVM_dev".to_string()),
            application: Some(ApplicationBinding {
                name: "Blender".to_string(),
                version: Some("4.3".to_string()),
                transpile_target: Some("python_bpy".to_string()),
            }),
            asset_context: None,
        }],
    }
}