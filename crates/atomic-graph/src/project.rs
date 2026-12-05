use crate::model::*;
use crate::validate::{validate_vpl, validate_vplproj, ValidationError};
use anyhow::{Context, Result};
use atomic_glyphs::repo_root;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ValidateOptions {
    pub check_glyph_paths: bool,
}

impl Default for ValidateOptions {
    fn default() -> Self {
        Self {
            check_glyph_paths: true,
        }
    }
}

#[derive(Debug)]
pub struct ProjectBundle {
    pub proj_path: PathBuf,
    pub project: VplProject,
    pub graph_path: PathBuf,
    pub graph: VplGraph,
}

pub fn load_vpl(path: &Path) -> Result<VplGraph> {
    let data = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    serde_json::from_str(&data).with_context(|| format!("parse {}", path.display()))
}

pub fn load_vplproj(path: &Path) -> Result<VplProject> {
    let data = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    serde_json::from_str(&data).with_context(|| format!("parse {}", path.display()))
}

pub fn save_vpl(path: &Path, graph: &VplGraph) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(graph)?;
    std::fs::write(path, data).with_context(|| path.display().to_string())
}

pub fn save_vplproj(path: &Path, proj: &VplProject) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(proj)?;
    std::fs::write(path, data).with_context(|| path.display().to_string())
}

pub fn load_project_bundle(proj_path: &Path) -> Result<ProjectBundle> {
    let proj_path = proj_path
        .canonicalize()
        .unwrap_or_else(|_| proj_path.to_path_buf());
    let project = load_vplproj(&proj_path)?;
    let base = proj_path
        .parent()
        .context("project parent directory")?;
    let graph_path = base.join(&project.vpl_graph_file);
    let graph = load_vpl(&graph_path)?;
    Ok(ProjectBundle {
        proj_path,
        project,
        graph_path,
        graph,
    })
}

pub fn validate_project(proj_path: &Path, options: &ValidateOptions) -> std::result::Result<(), ValidationError> {
    let bundle = load_project_bundle(proj_path).map_err(|e| ValidationError::Msg(e.to_string()))?;
    validate_vplproj(&bundle.project)?;
    validate_vpl(&bundle.graph)?;
    validate_project_cross_file(&bundle, options)?;
    Ok(())
}

fn validate_project_cross_file(
    bundle: &ProjectBundle,
    options: &ValidateOptions,
) -> std::result::Result<(), ValidationError> {
    use crate::validate::ValidationError as E;
    let binding_ids: std::collections::HashSet<_> = bundle
        .project
        .target_bindings
        .iter()
        .map(|b| b.binding_id.as_str())
        .collect();

    for node in &bundle.graph.nodes {
        if let Some(hb) = &node.host_binding {
            if !binding_ids.contains(hb.binding_id.as_str()) {
                return Err(E::Msg(format!(
                    "node {} host_binding.binding_id {} not found in project",
                    node.node_id, hb.binding_id
                )));
            }
        }
        if options.check_glyph_paths {
            check_glyph_ref_paths(&node.glyph_ref)?;
        }
    }
    Ok(())
}

fn check_glyph_ref_paths(glyph_ref: &GlyphRef) -> std::result::Result<(), ValidationError> {
    let root = repo_root();
    let glb = root.join(glyph_ref.glb.replace('/', std::path::MAIN_SEPARATOR_STR));
    if !glb.is_file() {
        return Err(ValidationError::Msg(format!(
            "glyph_ref.glb not found: {}",
            glb.display()
        )));
    }
    if let Some(g) = &glyph_ref.glyph {
        let p = root.join(g.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !p.is_file() {
            return Err(ValidationError::Msg(format!(
                "glyph_ref.glyph not found: {}",
                p.display()
            )));
        }
    }
    Ok(())
}
