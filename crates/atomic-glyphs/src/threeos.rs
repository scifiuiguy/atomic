use crate::style::{tint_for_symbol, GlyphStyle};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreeOsGlyphMeta {
    pub schema_version: u32,
    pub glyph_id: String,
    pub display_name: String,
    pub category: String,
    pub priority: i32,
    #[serde(default)]
    pub applies_to_extensions: Vec<String>,
    #[serde(default)]
    pub applies_to_mime: Vec<String>,
    pub box_state: Option<String>,
    pub bounds_m: [f32; 3],
    pub tint_rgba: [f32; 4],
}

impl ThreeOsGlyphMeta {
    pub fn for_symbol(symbol_id: &str, style: &GlyphStyle) -> Self {
        let tint = tint_for_symbol(symbol_id, style);
        let s = style.scale.max(0.25);
        Self {
            schema_version: 1,
            glyph_id: symbol_id.to_string(),
            display_name: symbol_id.to_string(),
            category: "app".to_string(),
            priority: 50,
            applies_to_extensions: vec![],
            applies_to_mime: vec![],
            box_state: None,
            bounds_m: [0.08 * s, 0.08 * s, 0.06 * s],
            tint_rgba: tint,
        }
    }
}