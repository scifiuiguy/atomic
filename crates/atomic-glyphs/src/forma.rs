use crate::icon_archetype::icon_body;
use crate::style::{symbol_hash_u64, tint_for_symbol, GlyphStyle};
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::tempdir;

pub fn eval_symbol(forma_bin: &Path, symbol_id: &str, style: &GlyphStyle) -> Result<Vec<u8>> {
    let script = glyph_script(symbol_id, style);
    let dir = tempdir().context("tempdir")?;
    let out_path = dir.path().join("glyph.glb");

    let mut child = Command::new(forma_bin)
        .arg("eval")
        .arg("--strict")
        .arg("--out")
        .arg(&out_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("spawn {}", forma_bin.display()))?;

    child
        .stdin
        .as_mut()
        .context("forma stdin")?
        .write_all(script.as_bytes())
        .context("write forma script")?;

    let output = child.wait_with_output().context("forma wait")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("forma eval failed: {err}");
    }

    std::fs::read(&out_path).with_context(|| format!("read {}", out_path.display()))
}

/// Low-poly class **icon** — one solid per symbol, silhouette tied to `symbol_id` when known.
pub fn glyph_script(symbol_id: &str, style: &GlyphStyle) -> String {
    let h = symbol_hash_u64(symbol_id);
    let [r, g, b, a] = tint_for_symbol(symbol_id, style);
    let scale = style.scale.max(0.35) * 1.2;
    let bevel = 0.005 + style.facets.clamp(0.0, 1.0) * 0.012;
    let bevel_segs = if style.facets > 0.5 { 2 } else { 1 };
    let yaw = ((h >> 8) % 48) as f32 - 24.0;
    let pitch = ((h >> 16) % 28) as f32 - 14.0;
    let body = icon_body(symbol_id, scale, bevel, bevel_segs);

    format!(
        r#"units("m")
# Atomic class icon — {symbol_id}
glyph = {body}
  | rot({pitch:.1}, {yaw:.1}, 0)
  | mat("glyph", color=({r:.3}, {g:.3}, {b:.3}, {a:.3}), alpha={a:.3}, metallic=0.12, roughness=0.48, double_sided=true)
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::GlyphStyle;

    #[test]
    fn glyph_script_varies_by_symbol() {
        let a = glyph_script("WheelSuspensionController", &GlyphStyle::default());
        let b = glyph_script("TelemetryPulseGraph", &GlyphStyle::default());
        assert_ne!(a, b);
        assert!(a.contains("torus"));
        assert!(b.contains("cone"));
    }
}