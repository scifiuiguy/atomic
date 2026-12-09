use atomic_glyphs::repo_root;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::registry::TranspileError;

/// JSON schema fields beyond `api_symbols` / `helpers_python` are documentation for tooling and agents.
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct BlenderCatalog {
    pub catalog_version: String,
    pub blender_version: String,
    #[serde(default)]
    pub custom_properties: HashMap<String, String>,
    #[serde(default)]
    pub default_object_name: Option<String>,
    #[serde(default)]
    pub ping_pong_interval_s: Option<f64>,
    #[serde(default)]
    pub amplitude_default: Option<f64>,
    pub api_symbols: HashMap<String, ApiSymbolEntry>,
    pub helpers_python: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct ApiSymbolEntry {
    #[serde(default)]
    pub symbol_ids: Vec<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub result_var: Option<String>,
    pub python_call: String,
}

pub fn catalog_path() -> PathBuf {
    repo_root().join("schemas").join("blender_symbols.json")
}

pub fn load_blender_catalog() -> Result<BlenderCatalog, TranspileError> {
    let path = catalog_path();
    let data = std::fs::read_to_string(&path).map_err(|e| {
        crate::registry::err(format!("read {}: {e}", path.display()))
    })?;
    serde_json::from_str(&data).map_err(|e| {
        crate::registry::err(format!("parse {}: {e}", path.display()))
    })
}

impl ApiSymbolEntry {
    pub fn format_call(&self, arg_values: &HashMap<String, String>) -> String {
        let mut s = self.python_call.clone();
        for (k, v) in arg_values {
            s = s.replace(&format!("{{{k}}}"), v);
        }
        s
    }
}