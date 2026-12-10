//! Glyph pipeline: forma subprocess → GLB → optional `.3glyph` metadata.

mod cache;
mod forma;
mod glb;
mod icon_archetype;
mod manifest;
mod style;
mod threeos;

pub use cache::{cache_key, repo_root, CachePaths, GlyphCache};
pub use manifest::{GlyphManifest, GlyphTier, ManifestEntry};
pub use style::GlyphStyle;
pub use threeos::ThreeOsGlyphMeta;

use anyhow::Result;
use std::path::Path;

/// Generate `.glb` (and `.3glyph` unless `glb_only`) for `symbol_id`.
pub fn generate_glyph(
    symbol_id: &str,
    style: &GlyphStyle,
    cache: &GlyphCache,
    forma_bin: &Path,
    glb_only: bool,
) -> Result<GenerateOutput> {
    let key = cache_key(symbol_id, style);
    if let Some(hit) = cache.get_existing(&key)? {
        return Ok(hit);
    }

    let glb_bytes = if forma_bin.is_file() {
        forma::eval_symbol(forma_bin, symbol_id, style)?
    } else {
        glb::fallback_box_glb(symbol_id, style)?
    };

    let meta = ThreeOsGlyphMeta::for_symbol(symbol_id, style);
    let outputs = cache.write_outputs(&key, symbol_id, &glb_bytes, &meta, glb_only)?;
    Ok(outputs)
}

#[derive(Debug, Clone)]
pub struct GenerateOutput {
    pub cache_key: String,
    pub glb_path: std::path::PathBuf,
    pub glyph_path: Option<std::path::PathBuf>,
}

/// Max concurrent forma jobs in batch mode.
pub const DEFAULT_BATCH_CONCURRENCY: usize = 4;

pub fn resolve_forma_bin() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("FORMA_BIN") {
        return std::path::PathBuf::from(p);
    }
    let repo = repo_root();
    let release = repo
        .join("tools")
        .join("forma")
        .join("target")
        .join("release")
        .join(exe_name("forma"));
    if release.is_file() {
        return release;
    }
    let debug = repo
        .join("tools")
        .join("forma")
        .join("target")
        .join("debug")
        .join(exe_name("forma"));
    if debug.is_file() {
        return debug;
    }
    std::path::PathBuf::from(exe_name("forma"))
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn fallback_generates_glb_and_3glyph() {
        let tmp = tempdir().unwrap();
        let cache = GlyphCache::new(CachePaths {
            root: tmp.path().to_path_buf(),
        });
        let out = generate_glyph(
            "WheelSuspensionController",
            &GlyphStyle::default(),
            &cache,
            std::path::Path::new("/nonexistent/forma"),
            false,
        )
        .unwrap();
        assert!(out.glb_path.is_file());
        assert!(out.glyph_path.as_ref().unwrap().is_file());
    }
}