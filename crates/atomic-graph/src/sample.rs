//! Reference sample graph aligned with `devlog/samples/example.*`.

use crate::model::*;
use atomic_glyphs::{cache_key, GlyphStyle};

pub fn example_project() -> VplProject {
    VplProject {
        project_version: "1.0".to_string(),
        vpl_graph_file: "example.3vpl".to_string(),
        language_mode: Some("universal_ir".to_string()),
        target_bindings: vec![TargetBinding {
            binding_id: "primary_wheel".to_string(),
            host_vm: Some("WinVM_02".to_string()),
            application: Some(ApplicationBinding {
                name: "Blender".to_string(),
                version: Some("4.3".to_string()),
                transpile_target: Some("python_bpy".to_string()),
            }),
            asset_context: Some(AssetContext {
                file_uri: Some("smb://nas/projects/rover/rover_main.blend".to_string()),
                scene_graph_path: Some("/Collection/Drivetrain/Wheel_FL".to_string()),
                fallback_guid: Some("a8f9-44c2-910b".to_string()),
                native_subpart_token: Some(String::new()),
            }),
        }],
    }
}

pub fn example_graph() -> VplGraph {
    let viewport_glyph = glyph_for_symbol("QuestStreamViewport");
    let wheel_glyph = glyph_for_symbol("WheelSuspensionController");
    let spline_glyph = glyph_for_symbol("SplinePathConstraint");

    let viewport_ports = vec![
        port(
            "vp_stream_in",
            PortRole::PropertySetIn,
            TypeRef::Object,
            "stream",
            None,
            None,
        ),
        port(
            "vp_frame_out",
            PortRole::PropertyGetOut,
            TypeRef::Object,
            "frame",
            None,
            None,
        ),
    ];

    let spline_ports = vec![
        port(
            "sp_path_in",
            PortRole::PropertySetIn,
            TypeRef::Object,
            "path",
            None,
            None,
        ),
        port(
            "sp_tangent_out",
            PortRole::PropertyGetOut,
            TypeRef::F32,
            "tangent",
            None,
            None,
        ),
        port(
            "sp_sample_in",
            PortRole::MethodInvokeIn,
            TypeRef::Void,
            "sampleAt",
            None,
            None,
        ),
        port(
            "sp_sample_return",
            PortRole::MethodReturnOut,
            TypeRef::Object,
            "sampleAt",
            Some("sp_sample_in".to_string()),
            None,
        ),
    ];

    let wheel_ports = vec![
        port(
            "wheel_max_in_ctrl",
            PortRole::PropertySetIn,
            TypeRef::F32,
            "max_torque",
            None,
            None,
        ),
        port(
            "wheel_max_in_agent",
            PortRole::PropertySetIn,
            TypeRef::F32,
            "max_torque",
            None,
            None,
        ),
        port(
            "wheel_max_out",
            PortRole::PropertyGetOut,
            TypeRef::F32,
            "max_torque",
            None,
            None,
        ),
        port(
            "wheel_apply_in",
            PortRole::MethodInvokeIn,
            TypeRef::Void,
            "applyDamping",
            None,
            None,
        ),
        port(
            "wheel_apply_return",
            PortRole::MethodReturnOut,
            TypeRef::F32,
            "applyDamping",
            Some("wheel_apply_in".to_string()),
            None,
        ),
        port(
            "wheel_apply_side",
            PortRole::MethodSideOut,
            TypeRef::Object,
            "onDampingApplied",
            None,
            Some("wheel_apply_in".to_string()),
        ),
    ];

    VplGraph {
        graph_version: "0.2.0".to_string(),
        id: "devlog_example".to_string(),
        nodes: vec![
            VplNode {
                node_id: "viewport".to_string(),
                symbol_id: "QuestStreamViewport".to_string(),
                glyph_ref: viewport_glyph,
                instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
                port_manifest: viewport_ports,
                host_binding: None,
                ir: None,
                runtime_multiplicity: 1,
                layout_hint: None,
            },
            VplNode {
                node_id: "wheel".to_string(),
                symbol_id: "WheelSuspensionController".to_string(),
                glyph_ref: wheel_glyph,
                instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
                port_manifest: wheel_ports,
                host_binding: Some(HostBinding {
                    binding_id: "primary_wheel".to_string(),
                }),
                ir: Some(serde_json::json!({})),
                runtime_multiplicity: 1,
                layout_hint: None,
            },
            VplNode {
                node_id: "spline".to_string(),
                symbol_id: "SplinePathConstraint".to_string(),
                glyph_ref: spline_glyph,
                instance_frame: INSTANCE_FRAME_HULL_V1.to_string(),
                port_manifest: spline_ports,
                host_binding: None,
                ir: None,
                runtime_multiplicity: 1,
                layout_hint: None,
            },
        ],
        edges: vec![
            edge(
                "viewport",
                "vp_frame_out",
                "wheel",
                "wheel_max_in_ctrl",
                EdgeKind::Data,
            ),
            edge(
                "viewport",
                "vp_frame_out",
                "wheel",
                "wheel_max_in_agent",
                EdgeKind::Data,
            ),
            edge(
                "wheel",
                "wheel_max_out",
                "spline",
                "sp_path_in",
                EdgeKind::Data,
            ),
        ],
        dialect: Some("universal_ir".to_string()),
        metadata: Some(serde_json::json!({ "title": "Devlog hero hull cluster" })),
    }
}

fn glyph_for_symbol(symbol_id: &str) -> GlyphRef {
    let key = cache_key(symbol_id, &GlyphStyle::default());
    glyph_ref_relative_paths(&key)
}

fn port(
    port_id: &str,
    role: PortRole,
    type_ref: TypeRef,
    member_id: &str,
    paired_port_id: Option<String>,
    invoke_port_id: Option<String>,
) -> PortEntry {
    let (pole, ring, direction) = role.expected_placement();
    PortEntry {
        port_id: port_id.to_string(),
        role,
        pole,
        ring,
        direction,
        type_ref,
        member_id: member_id.to_string(),
        paired_port_id,
        invoke_port_id,
    }
}

fn edge(from_node: &str, from_port: &str, to_node: &str, to_port: &str, kind: EdgeKind) -> VplEdge {
    VplEdge {
        from: PortEndpoint {
            node_id: from_node.to_string(),
            port_id: from_port.to_string(),
        },
        to: PortEndpoint {
            node_id: to_node.to_string(),
            port_id: to_port.to_string(),
        },
        edge_kind: kind,
    }
}