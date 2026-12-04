use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlyphStyle {
    /// Origami / faceted look intensity (0..1).
    #[serde(default = "default_facets")]
    pub facets: f32,
    /// Base size in metres (3OS glyph bounds ~0.08 m).
    #[serde(default = "default_scale")]
    pub scale: f32,
    /// Override tint (linear-ish sRGB); when unset, derived from `symbol_id`.
    pub tint: Option<[f32; 4]>,
}

fn default_facets() -> f32 {
    0.65
}

fn default_scale() -> f32 {
    1.0
}

impl Default for GlyphStyle {
    fn default() -> Self {
        Self {
            facets: default_facets(),
            scale: default_scale(),
            tint: None,
        }
    }
}

pub fn symbol_hash_u64(symbol_id: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    symbol_id.hash(&mut hasher);
    hasher.finish()
}

pub fn tint_for_symbol(symbol_id: &str, style: &GlyphStyle) -> [f32; 4] {
    if let Some(t) = style.tint {
        return t;
    }
    let h = symbol_hash_u64(symbol_id);
    let hue = (h % 360) as f32 / 360.0;
    let (r, g, b) = hsv_to_rgb(hue, 0.45, 0.92);
    let alpha = 0.52;
    [r, g, b, alpha]
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}