use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const GRAPH_FORMAT_VERSION: &str = "0.3.0";
pub const INSTANCE_FRAME_HULL_V1: &str = "hull_v1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VplGraph {
    pub graph_version: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<VplNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<VplEdge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialect: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VplNode {
    pub node_id: String,
    pub symbol_id: String,
    pub glyph_ref: GlyphRef,
    #[serde(default = "default_instance_frame")]
    pub instance_frame: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub port_manifest: Vec<PortEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_binding: Option<HostBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ir: Option<serde_json::Value>,
    #[serde(default = "default_runtime_multiplicity")]
    pub runtime_multiplicity: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout_hint: Option<LayoutHint>,
}

fn default_runtime_multiplicity() -> u32 {
    1
}

fn default_instance_frame() -> String {
    INSTANCE_FRAME_HULL_V1.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlyphRef {
    pub cache_key: String,
    pub glb: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HostBinding {
    pub binding_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LayoutHint {
    #[serde(default)]
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PortRole {
    PropertySetIn,
    PropertyGetOut,
    MethodInvokeIn,
    MethodReturnOut,
    MethodSideOut,
    ExecIn,
    ExecOut,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Pole {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Ring {
    Outer,
    Inner,
    Center,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TypeRef {
    Bool,
    I32,
    F32,
    String,
    Object,
    Void,
    Exec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PortEntry {
    pub port_id: String,
    pub role: PortRole,
    pub pole: Pole,
    pub ring: Ring,
    pub direction: Direction,
    pub type_ref: TypeRef,
    pub member_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_port_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoke_port_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PortEndpoint {
    pub node_id: String,
    pub port_id: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    Data,
    Exec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VplEdge {
    pub from: PortEndpoint,
    pub to: PortEndpoint,
    pub edge_kind: EdgeKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VplProject {
    pub project_version: String,
    pub vpl_graph_file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_bindings: Vec<TargetBinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TargetBinding {
    pub binding_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_vm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application: Option<ApplicationBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_context: Option<AssetContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApplicationBinding {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transpile_target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssetContext {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_uri: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_graph_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_subpart_token: Option<String>,
}

impl PortRole {
    pub fn expected_placement(self) -> (Pole, Ring, Direction) {
        use Direction::*;
        use Pole::*;
        use PortRole::*;
        use Ring::*;
        match self {
            PropertySetIn => (Top, Outer, In),
            PropertyGetOut => (Bottom, Outer, Out),
            MethodInvokeIn => (Top, Inner, In),
            MethodReturnOut => (Bottom, Outer, Out),
            MethodSideOut => (Bottom, Inner, Out),
            ExecIn => (Top, Center, In),
            ExecOut => (Bottom, Center, Out),
        }
    }
}

pub fn glyph_ref_relative_paths(cache_key: &str) -> GlyphRef {
    let prefix = format!(".atomic/cache/glyphs/{}/{}", &cache_key[..2], cache_key);
    GlyphRef {
        cache_key: cache_key.to_string(),
        glb: format!("{prefix}/glyph.glb"),
        glyph: Some(format!("{prefix}/glyph.3glyph")),
    }
}

pub fn empty_graph(id: &str) -> VplGraph {
    VplGraph {
        graph_version: GRAPH_FORMAT_VERSION.to_string(),
        id: id.to_string(),
        nodes: Vec::new(),
        edges: Vec::new(),
        dialect: None,
        metadata: None,
    }
}

pub fn minimal_project(vpl_graph_file: &str) -> VplProject {
    VplProject {
        project_version: "1.0".to_string(),
        vpl_graph_file: vpl_graph_file.to_string(),
        language_mode: None,
        target_bindings: Vec::new(),
    }
}

pub fn node_index(nodes: &[VplNode]) -> HashMap<&str, usize> {
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.node_id.as_str(), i))
        .collect()
}