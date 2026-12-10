use anyhow::{Context, Result};
use atomic_editor::{desktop, EditorSession};
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "atomic-editor", about = "Atomic graph editor (Phase 0.5)")]
struct Cli {
    project: PathBuf,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let cli = Cli::parse();
    let mut session = EditorSession::open(&cli.project).context("open project")?;
    session.layout_cluster()?;
    desktop::run_desktop(session)
}