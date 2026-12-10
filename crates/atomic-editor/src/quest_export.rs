use anyhow::{Context, Result};
use atomic_glyphs::repo_root;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::session::EditorSession;

pub const QUEST_EXPORT_VERSION: &str = "0.5.0";

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestGraphExport {
    pub export_version: String,
    pub cluster_id: String,
    pub layout_generation: u64,
    pub hulls: Vec<QuestHullEntry>,
    pub splines: Vec<QuestSplineEntry>,
    pub pulse: QuestPulseStub,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestHullEntry {
    pub node_id: String,
    pub symbol_id: String,
    pub position: [f32; 3],
    pub glb_repo_relative: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestSplineEntry {
    pub from_node_id: String,
    pub to_node_id: String,
    pub waypoints: Vec<[f32; 3]>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestPulseStub {
    pub tick: u64,
    pub active_node_ids: Vec<String>,
}

pub fn export_quest_bundle(session: &mut EditorSession, out_dir: &Path) -> Result<QuestGraphExport> {
    let snap = session.snapshot();
    let root = repo_root();
    std::fs::create_dir_all(out_dir)?;
    let mut hulls = Vec::new();
    for n in &snap.graph.nodes {
        let pos = snap
            .layout
            .hull_positions
            .get(&n.node_id)
            .copied()
            .unwrap_or([0.0, 0.0, 0.0]);
        hulls.push(QuestHullEntry {
            node_id: n.node_id.clone(),
            symbol_id: n.symbol_id.clone(),
            position: pos,
            glb_repo_relative: n.glyph_ref.glb.replace('\\', "/"),
        });
        let src = root.join(n.glyph_ref.glb.replace('/', std::path::MAIN_SEPARATOR_STR));
        if src.is_file() {
            let dest = out_dir.join("glyphs").join(format!("{}.glb", n.node_id));
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::copy(&src, &dest)
                .with_context(|| format!("copy glyph for {}", n.node_id))?;
        }
    }
    let splines: Vec<QuestSplineEntry> = snap
        .splines
        .iter()
        .map(|s| QuestSplineEntry {
            from_node_id: s.edge.from.node_id.clone(),
            to_node_id: s.edge.to.node_id.clone(),
            waypoints: s.waypoints.clone(),
        })
        .collect();
    let export = QuestGraphExport {
        export_version: QUEST_EXPORT_VERSION.to_string(),
        cluster_id: snap.graph.id.clone(),
        layout_generation: snap.layout.layout_generation,
        pulse: QuestPulseStub {
            tick: snap.pulse_tick,
            active_node_ids: snap.pulse_exec_nodes.clone(),
        },
        hulls,
        splines,
    };
    let json_path = out_dir.join("graph_export.json");
    std::fs::write(&json_path, serde_json::to_string_pretty(&export)?)?;
    Ok(export)
}

pub fn default_quest_out_dir(project_path: &Path) -> PathBuf {
    project_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("quest_export")
}