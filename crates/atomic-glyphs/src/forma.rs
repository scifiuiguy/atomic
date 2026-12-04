use crate::style::{symbol_hash_u64, tint_for_symbol, GlyphStyle};
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::tempdir;

pub fn eval_symbol(forma_bin: &Path, symbol_id: &str, style: &GlyphStyle) -> Result<Vec<u8>> {
    let script = forma_script(symbol_id, style);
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

fn forma_script(symbol_id: &str, style: &GlyphStyle) -> String {
    let h = symbol_hash_u64(symbol_id);
    let [r, g, b, a] = tint_for_symbol(symbol_id, style);
    let scale = style.scale.max(0.35);
    let w = 0.07 * scale * (0.9 + (h % 17) as f32 * 0.01);
    let d = 0.05 * scale * (0.9 + (h % 13) as f32 * 0.01);
    let hgt = 0.075 * scale;
    let bevel = 0.008 + style.facets.clamp(0.0, 1.0) * 0.012;
    let subsurf_line = if style.facets > 0.5 {
        "\n  | subsurf(levels=1)"
    } else {
        ""
    };

    format!(
        r#"units("m")
# Atomic node glyph — {symbol_id}
body = box({w:.5}, {hgt:.5}, {d:.5})
  | bevel(vertical, {bevel:.5}, segs=2){subsurf_line}
  | mat("glyph", color=({r:.3}, {g:.3}, {b:.3}, {a:.3}), alpha={a:.3}, metallic=0.2, roughness=0.38, double_sided=true)
"#
    )
}