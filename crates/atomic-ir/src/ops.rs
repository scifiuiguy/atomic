use serde::{Deserialize, Serialize};
use crate::types::IrType;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum IrOp {
    ConstBool {
        op_id: String,
        value: bool,
    },
    ConstF32 {
        op_id: String,
        value: f32,
    },
    Copy {
        op_id: String,
        from: String,
    },
    SetProperty {
        op_id: String,
        member_id: String,
        value: String,
    },
    GetProperty {
        op_id: String,
        member_id: String,
        result: String,
    },
    CallMethod {
        op_id: String,
        member_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        binding_id: Option<String>,
        args: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        result: Option<String>,
    },
    ForeignCall {
        op_id: String,
        binding_id: String,
        api_symbol: String,
        args: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        results: Vec<String>,
    },
    Return {
        op_id: String,
        value: Option<String>,
    },
    ExecWire {
        op_id: String,
        to: String,
    },
    Br {
        op_id: String,
        target: String,
    },
    CondBr {
        op_id: String,
        cond: String,
        then_target: String,
        else_target: String,
    },
    SourceLoc {
        op_id: String,
        file: String,
        line: u32,
    },
}

impl IrOp {
    pub fn op_id(&self) -> &str {
        match self {
            IrOp::ConstBool { op_id, .. }
            | IrOp::ConstF32 { op_id, .. }
            | IrOp::Copy { op_id, .. }
            | IrOp::SetProperty { op_id, .. }
            | IrOp::GetProperty { op_id, .. }
            | IrOp::CallMethod { op_id, .. }
            | IrOp::ForeignCall { op_id, .. }
            | IrOp::Return { op_id, .. }
            | IrOp::ExecWire { op_id, .. }
            | IrOp::Br { op_id, .. }
            | IrOp::CondBr { op_id, .. }
            | IrOp::SourceLoc { op_id, .. } => op_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParamIr {
    pub name: String,
    pub ty: IrType,
}