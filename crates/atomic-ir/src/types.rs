use atomic_graph::TypeRef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IrType {
    Bool,
    I32,
    F32,
    String,
    Ref,
    Object,
    Void,
    Exec,
}

impl IrType {
    pub fn to_type_ref(self) -> TypeRef {
        match self {
            IrType::Bool => TypeRef::Bool,
            IrType::I32 => TypeRef::I32,
            IrType::F32 => TypeRef::F32,
            IrType::String => TypeRef::String,
            IrType::Ref | IrType::Object => TypeRef::Object,
            IrType::Void => TypeRef::Void,
            IrType::Exec => TypeRef::Exec,
        }
    }
}