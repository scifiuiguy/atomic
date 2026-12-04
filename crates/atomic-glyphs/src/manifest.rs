use crate::style::GlyphStyle;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum GlyphTier {
    #[default]
    Hero,
    Coverage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub symbol_id: String,
    #[serde(default)]
    pub tier: GlyphTier,
    #[serde(default)]
    pub style: GlyphStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlyphManifest {
    pub entries: Vec<ManifestEntry>,
}

impl GlyphManifest {
    pub fn load(path: &Path) -> Result<Self> {
        let data = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
        serde_json::from_str(&data).context("parse glyph manifest")
    }

    pub fn hero_symbols(&self) -> Vec<&ManifestEntry> {
        self.entries
            .iter()
            .filter(|e| e.tier == GlyphTier::Hero)
            .collect()
    }
}