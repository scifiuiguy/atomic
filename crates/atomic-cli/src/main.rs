use anyhow::{bail, Context, Result};
use atomic_graph::{
    empty_graph, example_graph, example_project, load_vpl, load_vplproj, minimal_project,
    save_vpl, save_vplproj, validate_project, validate_vpl, validate_vplproj, ValidateOptions,
};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::thread;

#[derive(Parser)]
#[command(name = "atomic", version, about = "Atomic graph and project tooling")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate `.3vpl` / `.3vplproj` files or a project bundle.
    Validate {
        paths: Vec<PathBuf>,
        /// Load `.3vplproj` and linked `.3vpl` with cross-file checks.
        #[arg(long)]
        project: bool,
        /// Skip glyph cache file existence checks.
        #[arg(long)]
        no_check_glyphs: bool,
    },
    /// Write a new empty or devlog example project pair.
    Init {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        #[arg(long, default_value = "graph.3vpl")]
        graph_name: String,
        #[arg(long)]
        devlog_example: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate {
            paths,
            project,
            no_check_glyphs,
        } => cmd_validate(&paths, project, !no_check_glyphs),
        Commands::Init {
            dir,
            graph_name,
            devlog_example,
        } => cmd_init(&dir, &graph_name, devlog_example),
    }
}

fn cmd_validate(paths: &[PathBuf], project: bool, check_glyphs: bool) -> Result<()> {
    if paths.is_empty() {
        bail!("pass at least one path");
    }
    let opts = ValidateOptions {
        check_glyph_paths: check_glyphs,
    };

    let mut errors = Vec::new();
    let mut handles = Vec::new();
    for path in paths {
        let path = path.clone();
        let opts = opts.clone();
        handles.push(thread::spawn(move || validate_one(&path, project, &opts)));
    }
    for h in handles {
        if let Err(e) = h.join().unwrap() {
            errors.push(e.to_string());
        }
    }
    if errors.is_empty() {
        println!("ok ({} file(s))", paths.len());
        Ok(())
    } else {
        for e in &errors {
            eprintln!("{e}");
        }
        bail!("validation failed ({} error(s))", errors.len());
    }
}

fn validate_one(path: &Path, project_mode: bool, opts: &ValidateOptions) -> Result<()> {
    if project_mode || path.extension().and_then(|s| s.to_str()) == Some("3vplproj") {
        validate_project(path, opts).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    match ext {
        "3vpl" => validate_vpl(&load_vpl(path)?).map_err(|e| anyhow::anyhow!(e)),
        "3vplproj" => validate_vplproj(&load_vplproj(path)?).map_err(|e| anyhow::anyhow!(e)),
        _ => bail!("unknown extension for {}", path.display()),
    }
}

fn cmd_init(dir: &Path, graph_name: &str, devlog_example: bool) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    let (proj, graph, graph_file, proj_file) = if devlog_example {
        (
            example_project(),
            example_graph(),
            "example.3vpl".to_string(),
            "example.3vplproj".to_string(),
        )
    } else {
        let gf = graph_name.to_string();
        let pf = graph_name.replacen(".3vpl", ".3vplproj", 1);
        let pf = if pf.ends_with(".3vplproj") {
            pf
        } else {
            format!("{gf}.3vplproj")
        };
        (minimal_project(&gf), empty_graph("new_graph"), gf, pf)
    };
    let graph_path = dir.join(&graph_file);
    let proj_path = dir.join(&proj_file);
    save_vpl(&graph_path, &graph)?;
    let mut proj = proj;
    proj.vpl_graph_file = graph_file;
    save_vplproj(&proj_path, &proj)?;
    println!("{}", graph_path.display());
    println!("{}", proj_path.display());
    Ok(())
}