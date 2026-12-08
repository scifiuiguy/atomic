use serde::{Deserialize, Serialize};
use crate::ops::{IrOp, ParamIr};
use crate::types::IrType;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeIr {
    pub ir_version: String,
    #[serde(default = "default_multiplicity")]
    pub runtime_multiplicity: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<PropertyIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<MethodIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outbound_wires: Vec<WireIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exec_outbound: Vec<ExecWireIr>,
}

fn default_multiplicity() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PropertyIr {
    pub member_id: String,
    pub value_type: IrType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setter_port_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub getter_port_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MethodIr {
    pub method_id: String,
    pub subgraph_id: String,
    pub invoke_port_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_port_id: Option<String>,
  pub return_type: IrType,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<ParamIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub side_ports: Vec<SidePortIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body: Vec<IrOp>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SidePortIr {
    pub port_id: String,
    pub member_id: String,
    pub value_type: IrType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WireIr {
    pub from_port_id: String,
    pub to_node_id: String,
    pub to_port_id: String,
    #[serde(default)]
    pub edge_kind: WireKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WireKind {
    #[default]
    Data,
    Exec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExecWireIr {
    pub from_port_id: String,
    pub to_node_id: String,
    pub to_port_id: String,
}

impl NodeIr {
    pub fn parse_value(v: &serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(v.clone())
    }
}