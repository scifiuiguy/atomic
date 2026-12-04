mod glb_mesh;
mod render;

use anyhow::{Context, Result};
use atomic_glyphs::{
    generate_glyph, repo_root, resolve_forma_bin, GlyphCache, GlyphManifest, GlyphTier,
    CachePaths,
};
use clap::Parser;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Parser)]
#[command(name = "devlog-viewer", about = "Render hero glyph cluster to devlog/out")]
struct Cli {
    #[arg(long, default_value = "devlog/samples/glyph_manifest.json")]
    manifest: PathBuf,
    #[arg(long, default_value = "devlog/out")]
    out_dir: PathBuf,
    #[arg(long, default_value_t = 640)]
    width: u32,
    #[arg(long, default_value_t = 360)]
    height: u32,
    #[arg(long, default_value_t = 48)]
    frames: u32,
    /// Camera zoom; higher fills more of the frame (default tuned for glyph detail).
    #[arg(long, default_value_t = 1.35)]
    zoom: f32,
    #[arg(long)]
    ffmpeg: Option<PathBuf>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo = repo_root();
    std::env::set_current_dir(&repo)?;

    let manifest = GlyphManifest::load(&cli.manifest)?;
    let cache = GlyphCache::new(CachePaths::from_env());
    let forma = resolve_forma_bin();

    let heroes: Vec<_> = manifest
        .entries
        .iter()
        .filter(|e| e.tier == GlyphTier::Hero)
        .collect();

    let mut meshes: Vec<(glb_mesh::GlbMesh, [f32; 3])> = Vec::new();
    for (i, entry) in heroes.iter().enumerate() {
        let out = generate_glyph(
            &entry.symbol_id,
            &entry.style,
            &cache,
            &forma,
            false,
        )?;
        let mesh = glb_mesh::load_glb(&out.glb_path)?;
        let col = (i % 5) as f32;
        let row = (i / 5) as f32;
        meshes.push((mesh, [col * 0.14 - 0.28, row * -0.14 + 0.14, 0.0]));
    }

    let mesh_refs: Vec<(&glb_mesh::GlbMesh, [f32; 3])> =
        meshes.iter().map(|(m, o)| (m, *o)).collect();

    std::fs::create_dir_all(&cli.out_dir)?;
    let frames_dir = cli.out_dir.join("frames");
    std::fs::create_dir_all(&frames_dir)?;

    for f in 0..cli.frames {
        let angle = (f as f32 / cli.frames as f32) * std::f32::consts::TAU;
        let img = render::render_cluster(&mesh_refs, cli.width, cli.height, angle, cli.zoom);
        let path = frames_dir.join(format!("frame_{f:04}.png"));
        render::write_png(&path, &img, cli.width, cli.height)?;
    }

    let hero = frames_dir.join("frame_0000.png");
    std::fs::copy(&hero, cli.out_dir.join("hero.png"))?;

    if let Some(ffmpeg) = resolve_ffmpeg(cli.ffmpeg) {
        let gif = cli.out_dir.join("hero.gif");
        let pattern = frames_dir.join("frame_%04d.png");
        let status = Command::new(&ffmpeg)
            .args([
                "-y",
                "-framerate",
                "12",
                "-i",
                pattern.to_str().unwrap(),
                "-vf",
                "fps=12,scale=640:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
                "-loop",
                "0",
                gif.to_str().unwrap(),
            ])
            .status()
            .with_context(|| format!("ffmpeg at {}", ffmpeg.display()))?;
        if !status.success() {
            anyhow::bail!("ffmpeg failed");
        }
        println!("{}", gif.display());
    }

    println!("{}", cli.out_dir.join("hero.png").display());
    Ok(())
}

fn resolve_ffmpeg(cli_override: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(p) = cli_override {
        return p.is_file().then_some(p);
    }
    if let Ok(s) = std::env::var("FFMPEG") {
        let p = PathBuf::from(&s);
        if p.is_file() {
            return Some(p);
        }
    }
    if ffmpeg_on_path() {
        return Some(PathBuf::from("ffmpeg"));
    }
    None
}

fn ffmpeg_on_path() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}