use anyhow::{Context, Result};
use atomic-glyphs::{
    generate_glyph, resolve_forma_bin, GlyphCache, GlyphManifest, GlyphStyle, CachePaths,
    DEFAULT_BATCH_CONCURRENCY,
};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

#[derive(Parser)]
#[command(name = "atomic-glyph", version, about = "Atomic forma-backed node glyphs")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate one symbol → `.glb` + `.3glyph` in cache (and optional copy paths).
    Generate {
        symbol_id: String,
        #[arg(long, default_value_t = false)]
        glb_only: bool,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Generate all entries from a manifest JSON file.
    Batch {
        #[arg(long, default_value = "devlog/samples/glyph_manifest.json")]
        manifest: PathBuf,
        #[arg(long, default_value_t = false)]
        glb_only: bool,
        #[arg(long, default_value_t = DEFAULT_BATCH_CONCURRENCY)]
        jobs: usize,
    },
    /// Remove `.atomic/cache/glyphs/`.
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },
}

#[derive(Subcommand)]
enum CacheAction {
    Clear,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
  match cli.command {
        Commands::Generate {
            symbol_id,
            glb_only,
            out_dir,
        } => {
            let cache = GlyphCache::new(CachePaths::from_env());
            let forma = resolve_forma_bin();
            let out = generate_glyph(&symbol_id, &GlyphStyle::default(), &cache, &forma, glb_only)?;
            println!("{}", out.glb_path.display());
            if let Some(g) = &out.glyph_path {
                println!("{}", g.display());
            }
            if let Some(dir) = out_dir {
                copy_outputs(&out, &dir, &symbol_id)?;
            }
        }
        Commands::Batch {
            manifest,
            glb_only,
            jobs,
        } => {
            let manifest = GlyphManifest::load(&manifest)?;
            let total_entries = manifest.entries.len();
            let cache = Arc::new(GlyphCache::new(CachePaths::from_env()));
            let forma = Arc::new(resolve_forma_bin());
            let jobs = jobs.max(1);
            let mut handles = Vec::new();
            let entries: Vec<_> = manifest.entries.into_iter().collect();
            for chunk in entries.chunks((entries.len() + jobs - 1) / jobs) {
                let chunk = chunk.to_vec();
                let cache = Arc::clone(&cache);
                let forma = Arc::clone(&forma);
                handles.push(thread::spawn(move || {
                    let mut ok = 0usize;
                    for entry in chunk {
                        match generate_glyph(
                            &entry.symbol_id,
                            &entry.style,
                            &cache,
                            &forma,
                            glb_only,
                        ) {
                            Ok(_) => ok += 1,
                            Err(e) => eprintln!("{}: {e:#}", entry.symbol_id),
                        }
                    }
                    ok
                }));
            }
            let total: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
            println!("generated {total}/{total_entries}");
        }
        Commands::Cache { action } => match action {
            CacheAction::Clear => {
                GlyphCache::new(CachePaths::from_env()).clear_all()?;
                println!("cache cleared");
            }
        },
    }
    Ok(())
}

fn copy_outputs(
    out: &atomic-glyphs::GenerateOutput,
    dir: &std::path::Path,
    symbol_id: &str,
) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let glb_dst = dir.join(format!("{symbol_id}.glb"));
    std::fs::copy(&out.glb_path, &glb_dst).context("copy glb")?;
    if let Some(g) = &out.glyph_path {
        std::fs::copy(g, dir.join(format!("{symbol_id}.3glyph"))).context("copy 3glyph")?;
    }
    Ok(())
}