//! `blender_smoke` gate graph — OnTick driver, ping-pong uniform scale (Phase 0.4).

use atomic_graph::{glyph_ref_relative_paths, HostBinding, VplGraph, VplNode, INSTANCE_FRAME_HULL_V1};
use atomic_glyphs::{cache_key, GlyphStyle};

use crate::node_ir::{ExecWireIr, MethodIr, NodeIr, PropertyIr, WireIr};
use crate::ops::{IrOp, ParamIr};
use crate::types::IrType;
use crate::{apply_node_ir, IR_VERSION};

pub fn blender_smoke_graph() -> VplGraph {
    let mut graph = VplGraph {
        graph_version: "0.3.0".to_string(),
        id: "blender_smoke".to_string(),
        nodes: vec![
            on_tick_node(),
            amplitude_node(),
            get_object_node(),
            ping_node(),
            scale_node(),
            log_node(),
        ],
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

fn binding() -> HostBinding {
    HostBinding {
        binding_id: "lab_blender".to_string(),
    }
}

fn on_tick_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: Vec::new(),
        methods: Vec::new(),
        outbound_wires: Vec::new(),
        exec_outbound: vec![ExecWireIr {
            from_port_id: "on_tick_exec_out".to_string(),
            to_node_id: "get_object".to_string(),
            to_port_id: "get_object_exec_in".to_string(),
        }],
    };
    node("on_tick", "OnTick", None, ir)
}

fn amplitude_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: Vec::new(),
        methods: vec![MethodIr {
            method_id: "read".to_string(),
            subgraph_id: "amplitude_read".to_string(),
            invoke_port_id: "amplitude_read_in".to_string(),
            return_port_id: Some("amplitude_out".to_string()),
            return_type: IrType::F32,
            params: Vec::new(),
            side_ports: Vec::new(),
            body: vec![IrOp::ConstF32 {
                op_id: "amp_const".to_string(),
                value: 0.12,
            }],
        }],
        outbound_wires: vec![WireIr {
            from_port_id: "amplitude_out".to_string(),
            to_node_id: "scale".to_string(),
            to_port_id: "scale_amplitude_in".to_string(),
            edge_kind: crate::node_ir::WireKind::Data,
        }],
        exec_outbound: Vec::new(),
    };
    node("amplitude", "F32Literal", None, ir)
}

fn get_object_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: vec![PropertyIr {
            member_id: "object".to_string(),
            value_type: IrType::Object,
            setter_port_id: None,
            getter_port_id: Some("get_object_out".to_string()),
        }],
        methods: vec![MethodIr {
            method_id: "on_exec".to_string(),
            subgraph_id: "get_object_on_exec".to_string(),
            invoke_port_id: "get_object_invoke".to_string(),
            return_port_id: None,
            return_type: IrType::Void,
            params: Vec::new(),
            side_ports: Vec::new(),
            body: vec![IrOp::ForeignCall {
                op_id: "fc_get".to_string(),
                binding_id: "lab_blender".to_string(),
                api_symbol: "get_object".to_string(),
                args: Vec::new(),
                results: vec!["object".to_string()],
            }],
        }],
        outbound_wires: vec![
            WireIr {
                from_port_id: "get_object_out".to_string(),
                to_node_id: "ping".to_string(),
                to_port_id: "ping_object_in".to_string(),
                edge_kind: crate::node_ir::WireKind::Data,
            },
            WireIr {
                from_port_id: "get_object_out".to_string(),
                to_node_id: "scale".to_string(),
                to_port_id: "scale_object_in".to_string(),
                edge_kind: crate::node_ir::WireKind::Data,
            },
        ],
        exec_outbound: vec![ExecWireIr {
            from_port_id: "get_object_exec_out".to_string(),
            to_node_id: "ping".to_string(),
            to_port_id: "ping_exec_in".to_string(),
        }],
    };
    node("get_object", "GetObject", Some(binding()), ir)
}

fn ping_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: vec![PropertyIr {
            member_id: "object".to_string(),
            value_type: IrType::Object,
            setter_port_id: Some("ping_object_in".to_string()),
            getter_port_id: None,
        }],
        methods: vec![MethodIr {
            method_id: "on_exec".to_string(),
            subgraph_id: "ping_on_exec".to_string(),
            invoke_port_id: "ping_invoke".to_string(),
            return_port_id: None,
            return_type: IrType::Void,
            params: vec![ParamIr {
                name: "object".to_string(),
                ty: IrType::Object,
            }],
            side_ports: Vec::new(),
            body: vec![IrOp::ForeignCall {
                op_id: "fc_ping".to_string(),
                binding_id: "lab_blender".to_string(),
                api_symbol: "tick_ping_pong_sign".to_string(),
                args: vec!["object".to_string()],
                results: Vec::new(),
            }],
        }],
        outbound_wires: Vec::new(),
        exec_outbound: vec![ExecWireIr {
            from_port_id: "ping_exec_out".to_string(),
            to_node_id: "scale".to_string(),
            to_port_id: "scale_exec_in".to_string(),
        }],
    };
    node("ping", "SetCustomProperty", Some(binding()), ir)
}

fn scale_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: vec![
            PropertyIr {
                member_id: "object".to_string(),
                value_type: IrType::Object,
                setter_port_id: Some("scale_object_in".to_string()),
                getter_port_id: None,
            },
            PropertyIr {
                member_id: "amplitude".to_string(),
                value_type: IrType::F32,
                setter_port_id: Some("scale_amplitude_in".to_string()),
                getter_port_id: None,
            },
        ],
        methods: vec![MethodIr {
            method_id: "on_exec".to_string(),
            subgraph_id: "scale_on_exec".to_string(),
            invoke_port_id: "scale_invoke".to_string(),
            return_port_id: None,
            return_type: IrType::Void,
            params: vec![
                ParamIr {
                    name: "object".to_string(),
                    ty: IrType::Object,
                },
                ParamIr {
                    name: "amplitude".to_string(),
                    ty: IrType::F32,
                },
            ],
            side_ports: Vec::new(),
            body: vec![IrOp::ForeignCall {
                op_id: "fc_scale".to_string(),
                binding_id: "lab_blender".to_string(),
                api_symbol: "apply_uniform_ping_pong_scale".to_string(),
                args: vec!["object".to_string(), "amplitude".to_string()],
                results: Vec::new(),
            }],
        }],
        outbound_wires: Vec::new(),
        exec_outbound: vec![ExecWireIr {
            from_port_id: "scale_exec_out".to_string(),
            to_node_id: "log".to_string(),
            to_port_id: "log_exec_in".to_string(),
        }],
    };
    node("scale", "PingPongScale", Some(binding()), ir)
}

fn log_node() -> VplNode {
    let ir = NodeIr {
        ir_version: IR_VERSION.to_string(),
        runtime_multiplicity: 1,
        properties: Vec::new(),
        methods: vec![MethodIr {
            method_id: "on_exec".to_string(),
            subgraph_id: "log_on_exec".to_string(),
            invoke_port_id: "log_invoke".to_string(),
            return_port_id: None,
            return_type: IrType::Void,
            params: Vec::new(),
            side_ports: Vec::new(),
            body: vec![IrOp::ForeignCall {
                op_id: "fc_log".to_string(),
                binding_id: "lab_blender".to_string(),
                api_symbol: "log_tick".to_string(),
                args: vec!["\"ping-pong tick\"".to_string()],
                results: Vec::new(),
            }],
        }],
        outbound_wires: Vec::new(),
        exec_outbound: Vec::new(),
    };
    node("log", "Log", Some(binding()), ir)
}

fn node(node_id: &str, symbol_id: &str, host: Option<HostBinding>, ir: NodeIr) -> VplNode {
    VplNode {
        node_id: node_id.to_string(),
        symbol_id: symbol_id.to_string(),
        glyph_ref: glyph(symbol_id),
        instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
        port_manifest: Vec::new(),
        host_binding: host,
        ir: Some(serde_json::to_value(&ir).unwrap()),
        runtime_multiplicity: ir.runtime_multiplicity,
        layout_hint: None,
    }
}

pub fn blender_smoke_project() -> atomic_graph::VplProject {
    use atomic_graph::{ApplicationBinding, TargetBinding, VplProject};
    VplProject {
        project_version: "1.0".to_string(),
        vpl_graph_file: "blender_smoke.3vpl".to_string(),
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