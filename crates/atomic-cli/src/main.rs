use anyhow::{bail, Context, Result};
use atomic_graph::{
    empty_graph, example_graph, example_project, load_vpl, load_vplproj, minimal_project,
    save_vpl, save_vplproj, validate_project, validate_vpl, validate_vplproj, ValidateOptions,
};
use atomic_ir::{
    blender_smoke::{blender_smoke_graph, blender_smoke_project},
    smoke::{ir_smoke_graph, ir_smoke_project},
    sync_graph_from_ir,
};
use atomic_transpile::{transpile_project_paths, TARGET_STUB_PY};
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
        #[arg(long)]
        ir_smoke_example: bool,
        #[arg(long)]
        blender_smoke_example: bool,
    },
    /// Sync port_manifest and edges from node `ir` fields.
    Lower {
        path: PathBuf,
        #[arg(long)]
        write: bool,
    },
    /// Transpile project (IR normalize + sync + backends).
    Transpile {
        project: PathBuf,
        #[arg(long)]
        target: Vec<String>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Bundle graph layout + glyph GLBs for Quest graph preview (tier 2).
    ExportQuest {
        project: PathBuf,
        #[arg(long)]
        out_dir: Option<PathBuf>,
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
            ir_smoke_example,
            blender_smoke_example,
        } => cmd_init(
            &dir,
            &graph_name,
            devlog_example,
            ir_smoke_example,
            blender_smoke_example,
        ),
        Commands::Lower { path, write } => cmd_lower(&path, write),
        Commands::Transpile {
            project,
            target,
            out_dir,
        } => cmd_transpile(&project, &target, out_dir.as_deref()),
        Commands::ExportQuest { project, out_dir } => {
            cmd_export_quest(&project, out_dir.as_deref())
        }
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

fn cmd_lower(path: &Path, write: bool) -> Result<()> {
    let mut graph = load_vpl(path)?;
    sync_graph_from_ir(&mut graph).map_err(|e| anyhow::anyhow!(e))?;
    validate_vpl(&graph).map_err(|e| anyhow::anyhow!(e))?;
    if write {
        save_vpl(path, &graph)?;
    }
    println!("ok: {} nodes, {} edges", graph.nodes.len(), graph.edges.len());
    Ok(())
}

fn cmd_export_quest(project: &Path, out_dir: Option<&Path>) -> Result<()> {
    use atomic_editor::{
        quest_export::{default_quest_out_dir, export_quest_bundle},
        EditorSession,
    };
    let mut session = EditorSession::open(project)?;
    session.layout_cluster()?;
    let dir = out_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| default_quest_out_dir(project));
    let export = export_quest_bundle(&mut session, &dir)?;
    session.save()?;
    println!(
        "{}",
        dir.join("graph_export.json").display()
    );
    println!("cluster={} hulls={}", export.cluster_id, export.hulls.len());
    Ok(())
}

fn cmd_transpile(project: &Path, targets: &[String], out_dir: Option<&Path>) -> Result<()> {
    let target_refs: Vec<&str> = if targets.is_empty() {
        vec![TARGET_STUB_PY]
    } else {
        targets.iter().map(String::as_str).collect()
    };
    let outputs = transpile_project_paths(project, &target_refs)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    if let Some(dir) = out_dir {
        std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    }
    for out in outputs {
        for art in &out.artifacts {
            if let Some(dir) = out_dir {
                let path = dir.join(&art.path);
                std::fs::write(&path, &art.content)
                    .with_context(|| path.display().to_string())?;
                if let Some(map) = &art.line_map {
                    let map_path = path.with_extension("line_map.json");
                    let data = serde_json::to_string_pretty(map)?;
                    std::fs::write(&map_path, data)
                        .with_context(|| map_path.display().to_string())?;
                }
                println!("{}", path.display());
            } else {
                println!("# target={} file={}", out.target, art.path);
                println!("{}", art.content);
            }
        }
    }
    Ok(())
}

fn cmd_init(
    dir: &Path,
    graph_name: &str,
    devlog_example: bool,
    ir_smoke_example: bool,
    blender_smoke_example: bool,
) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    let (proj, mut graph, graph_file, proj_file) = if blender_smoke_example {
        (
            blender_smoke_project(),
            blender_smoke_graph(),
            "blender_smoke.3vpl".to_string(),
            "blender_smoke.3vplproj".to_string(),
        )
    } else if ir_smoke_example {
        (
            ir_smoke_project(),
            ir_smoke_graph(),
            "ir_smoke.3vpl".to_string(),
            "ir_smoke.3vplproj".to_string(),
        )
    } else if devlog_example {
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
    if ir_smoke_example || blender_smoke_example {
        sync_graph_from_ir(&mut graph).map_err(|e| anyhow::anyhow!(e))?;
    }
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