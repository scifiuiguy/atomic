use crate::GenerateOutput;
use crate::style::GlyphStyle;
use crate::threeos::ThreeOsGlyphMeta;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub struct CachePaths {
    pub root: PathBuf,
}

impl CachePaths {
    pub fn from_repo_root(repo_root: &Path) -> Self {
        Self {
            root: repo_root.join(".atomic").join("cache").join("glyphs"),
        }
    }

    pub fn from_env() -> Self {
        if let Ok(p) = std::env::var("ATOMIC_GLYPH_CACHE") {
            return Self { root: PathBuf::from(p) };
        }
        Self::from_repo_root(&crate::repo_root())
    }
}

pub fn repo_root() -> PathBuf {
    std::env::var("ATOMIC_REPO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
        })
}

pub fn cache_key(symbol_id: &str, style: &GlyphStyle) -> String {
    let payload = serde_json::json!({
        "symbol_id": symbol_id,
        "style": style,
        "generator": "atomic-glyphs/class-icon-archetype-v2",
    });
    let digest = Sha256::digest(payload.to_string().as_bytes());
    hex::encode(digest)
}

pub struct GlyphCache {
    paths: CachePaths,
}

impl GlyphCache {
    pub fn new(paths: CachePaths) -> Self {
        Self { paths }
    }

    pub fn root(&self) -> &Path {
        &self.paths.root
    }

    fn entry_dir(&self, key: &str) -> PathBuf {
        self.paths.root.join(&key[..2]).join(key)
    }

    pub fn get_existing(&self, key: &str) -> Result<Option<GenerateOutput>> {
        let dir = self.entry_dir(key);
        let glb = dir.join("glyph.glb");
        if !glb.is_file() {
            return Ok(None);
        }
        let glyph_path = dir.join("glyph.3glyph");
        Ok(Some(GenerateOutput {
            cache_key: key.to_string(),
            glb_path: glb,
            glyph_path: glyph_path.is_file().then_some(glyph_path),
        }))
    }

    pub fn write_outputs(
        &self,
        key: &str,
        symbol_id: &str,
        glb_bytes: &[u8],
        meta: &ThreeOsGlyphMeta,
        glb_only: bool,
    ) -> Result<GenerateOutput> {
        let dir = self.entry_dir(key);
        fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;

        let glb_path = dir.join("glyph.glb");
        fs::write(&glb_path, glb_bytes).with_context(|| format!("write {}", glb_path.display()))?;

        fs::write(
            dir.join("meta.json"),
            serde_json::to_string_pretty(&serde_json::json!({
                "symbol_id": symbol_id,
                "cache_key": key,
                "meta": meta,
            }))?,
        )?;

        let glyph_path = if glb_only {
            None
        } else {
            let glyph_bytes = crate::glb::inject_threeos_glyph(glb_bytes, meta)?;
            let p = dir.join("glyph.3glyph");
            fs::write(&p, &glyph_bytes).with_context(|| format!("write {}", p.display()))?;
            Some(p)
        };

        Ok(GenerateOutput {
            cache_key: key.to_string(),
            glb_path,
            glyph_path,
        })
    }

    pub fn clear_all(&self) -> Result<()> {
        if self.paths.root.is_dir() {
            fs::remove_dir_all(&self.paths.root)
                .with_context(|| format!("remove {}", self.paths.root.display()))?;
        }
        Ok(())
    }
}