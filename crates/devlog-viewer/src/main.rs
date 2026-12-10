mod glb_mesh;
mod graph_scene;
mod hull_v1;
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
#[command(name = "devlog-viewer", about = "Render glyph grid and graph hull clusters to devlog/out")]
struct Cli {
    #[arg(long, default_value = "devlog/samples/glyph_manifest.json")]
    manifest: PathBuf,
    #[arg(long)]
    project: Option<PathBuf>,
    #[arg(long, default_value = "devlog/out")]
    out_dir: PathBuf,
    #[arg(long, default_value_t = 640)]
    width: u32,
    #[arg(long, default_value_t = 360)]
    height: u32,
    #[arg(long, default_value_t = 48)]
    frames: u32,
    #[arg(long, default_value_t = 2.15)]
    zoom: f32,
    #[arg(long, default_value_t = 1.2)]
    graph_zoom: f32,
    #[arg(long)]
    ffmpeg: Option<PathBuf>,
    #[arg(long)]
    graph_only: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo = repo_root();
    std::env::set_current_dir(&repo)?;

    std::fs::create_dir_all(&cli.out_dir)?;

    if !cli.graph_only {
        render_hero_grid(&cli)?;
    }

    if let Some(ref proj) = cli.project {
        render_graph_project(proj, &cli)?;
    } else if cli.graph_only {
        anyhow::bail!("--graph-only requires --project");
    }

    Ok(())
}

fn render_hero_grid(cli: &Cli) -> Result<()> {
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
        const COLS: f32 = 5.0;
        const SPACING: f32 = 0.26;
        let col = (i as f32) % COLS;
        let row = (i as f32 / COLS).floor();
        meshes.push((
            mesh,
            [
                col * SPACING - SPACING * (COLS - 1.0) * 0.5,
                row * -SPACING + SPACING * 0.35,
                0.0,
            ],
        ));
    }

    let mesh_refs: Vec<(&glb_mesh::GlbMesh, [f32; 3])> =
        meshes.iter().map(|(m, o)| (m, *o)).collect();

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

    if let Some(ffmpeg) = resolve_ffmpeg(cli.ffmpeg.clone()) {
        let gif = cli.out_dir.join("hero.gif");
        let pattern = frames_dir.join("frame_%04d.png");
        run_ffmpeg_gif(&ffmpeg, &pattern, &gif)?;
        println!("{}", gif.display());
    }

    println!("{}", cli.out_dir.join("hero.png").display());
    Ok(())
}

fn render_graph_project(project: &PathBuf, cli: &Cli) -> Result<()> {
    let scene = graph_scene::load_graph_scene(project)?;
    let frames_dir = cli.out_dir.join("graph_frames");
    std::fs::create_dir_all(&frames_dir)?;

    let frame_count = cli.frames.min(48).max(24);
    let camera_yaw = render::GRAPH_CAMERA_YAW;
    let n = scene.instances.len();
    for f in 0..frame_count {
        let core_spin = (f as f32 / frame_count as f32) * std::f32::consts::TAU;
        let core_yaws: Vec<f32> = (0..n).map(|_| core_spin).collect();
        let img = render::render_graph(
            &scene,
            cli.width,
            cli.height,
            camera_yaw,
            cli.graph_zoom,
            &core_yaws,
        );
        let path = frames_dir.join(format!("graph_{f:04}.png"));
        render::write_png(&path, &img, cli.width, cli.height)?;
    }

    let still = frames_dir.join("graph_0000.png");
    std::fs::copy(&still, cli.out_dir.join("spec_cluster.png"))?;

    if let Some(ffmpeg) = resolve_ffmpeg(cli.ffmpeg.clone()) {
        let gif = cli.out_dir.join("spec_cluster.gif");
        let pattern = frames_dir.join("graph_%04d.png");
        run_ffmpeg_gif(&ffmpeg, &pattern, &gif)?;
        println!("{}", gif.display());
    }

    println!("{}", cli.out_dir.join("spec_cluster.png").display());
    Ok(())
}

fn run_ffmpeg_gif(ffmpeg: &PathBuf, pattern: &PathBuf, gif: &PathBuf) -> Result<()> {
    let status = Command::new(ffmpeg)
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