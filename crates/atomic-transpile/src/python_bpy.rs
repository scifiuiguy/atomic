use std::collections::HashMap;

use atomic_graph::{VplGraph, VplProject};
use atomic_ir::{IrOp, NodeIr};

use crate::catalog::{load_blender_catalog, BlenderCatalog};
use crate::registry::{
    EmittedArtifact, LineMapEntry, MethodSubgraph, TranspileBackend, TranspileError, TranspileOutput,
};
use crate::tick_plan::{
    build_tick_plan, const_f32_from_read, data_sources, on_exec_method, slot_key, TickPlan,
};
use crate::TARGET_PYTHON_BPY;

pub struct PythonBpyBackend;

impl TranspileBackend for PythonBpyBackend {
    fn target_id(&self) -> &'static str {
        TARGET_PYTHON_BPY
    }

    fn emit(
        &self,
        graph: &VplGraph,
        proj: &VplProject,
        _subgraphs: &[MethodSubgraph],
    ) -> Result<TranspileOutput, TranspileError> {
        let catalog = load_blender_catalog()?;
        let plan = build_tick_plan(graph)?;
        let data_in = data_sources(graph);
        emit_behavior(graph, proj, &catalog, &plan, &data_in)
    }
}

fn emit_behavior(
    graph: &VplGraph,
    proj: &VplProject,
    catalog: &BlenderCatalog,
    plan: &TickPlan,
    data_in: &HashMap<(String, String), (String, String)>,
) -> Result<TranspileOutput, TranspileError> {
    let mut lines: Vec<String> = Vec::new();
    let mut line_map: Vec<LineMapEntry> = Vec::new();

    lines.push("# Atomic python_bpy transpile (Phase 0.4)".to_string());
    lines.push(format!("# graph: {} v{}", graph.id, graph.graph_version));
    lines.push(format!("# project: {}", proj.vpl_graph_file));
    lines.push(format!(
        "# blender: {} (catalog {})",
        catalog.blender_version, catalog.catalog_version
    ));
    lines.push(String::new());

    lines.extend(catalog.helpers_python.clone());
    lines.push(String::new());

    lines.push("_ATOMIC_ENV = {}".to_string());
    lines.push(String::new());

    lines.push("def _atomic_resolve_slot(node_id, port_id, env):".to_string());
    lines.push("    key = f\"{node_id}.{port_id}\"".to_string());
    lines.push("    if key in env:".to_string());
    lines.push("        return env[key]".to_string());
    lines.push("    raise KeyError(f\"atomic: missing data {key}\")".to_string());
    lines.push(String::new());

    for node in &graph.nodes {
        if let Some(v) = const_f32_from_read(node) {
            let key = slot_key(&node.node_id, "amplitude_out");
            lines.push(format!("_ATOMIC_ENV[{key:?}] = {v}"));
        }
    }
    lines.push(String::new());

    lines.push("def _atomic_on_tick():".to_string());
    lines.push("    env = dict(_ATOMIC_ENV)".to_string());

    for node_id in &plan.exec_order {
        let node = graph
            .nodes
            .iter()
            .find(|n| n.node_id == *node_id)
            .ok_or_else(|| crate::registry::err(format!("missing node {node_id}")))?;

        bind_input_data(node, data_in, &mut lines);

        let Some(method) = on_exec_method(node) else {
            continue;
        };
        let ir: NodeIr = serde_json::from_value(node.ir.clone().unwrap())
            .map_err(|e| crate::registry::err(e.to_string()))?;

        for op in &method.body {
            match op {
                IrOp::ForeignCall {
                    op_id,
                    api_symbol,
                    args,
                    results,
                    ..
                } => {
                    let entry = catalog.api_symbols.get(api_symbol).ok_or_else(|| {
                        crate::registry::err(format!(
                            "api_symbol {api_symbol} not in blender_symbols.json"
                        ))
                    })?;
                    let mut arg_vals = HashMap::new();
                    for (i, a) in args.iter().enumerate() {
                        let resolved = resolve_arg(a, node_id, data_in, &ir)?;
                        if let Some(name) = entry.args.get(i) {
                            arg_vals.insert(name.clone(), resolved);
                        } else {
                            arg_vals.insert(a.clone(), resolved);
                        }
                    }
                    let call = entry.format_call(&arg_vals);
                    let stmt = if let Some(rv) = results.first() {
                        format!("    {rv} = {call}")
                    } else {
                        format!("    {call}")
                    };
                    lines.push(stmt);
                    line_map.push(LineMapEntry {
                        op_id: op_id.clone(),
                        line: lines.len() as u32,
                    });
                    if let Some(rv) = results.first() {
                        if let Some(prop) = ir.properties.iter().find(|p| p.member_id == *rv) {
                            if let Some(pid) = &prop.getter_port_id {
                                let k = slot_key(node_id, pid);
                                lines.push(format!("    env[{k:?}] = {rv}"));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    lines.push("    return _PING_PONG_INTERVAL".to_string());
    lines.push(String::new());

    lines.push("_atomic_timer = None".to_string());
    lines.push(String::new());
    lines.push("def atomic_register_tick():".to_string());
    lines.push("    global _atomic_timer".to_string());
    lines.push("    if _atomic_timer is not None:".to_string());
    lines.push("        bpy.app.timers.unregister(_atomic_timer)".to_string());
    lines.push(
        "    _atomic_timer = bpy.app.timers.register(_atomic_on_tick, first_interval=0.1)".to_string(),
    );
    lines.push(String::new());
    lines.push("def atomic_unregister_tick():".to_string());
    lines.push("    global _atomic_timer".to_string());
    lines.push("    if _atomic_timer is not None:".to_string());
    lines.push("        bpy.app.timers.unregister(_atomic_timer)".to_string());
    lines.push("        _atomic_timer = None".to_string());
    lines.push(String::new());
    lines.push("if __name__ == \"__main__\":".to_string());
    lines.push("    atomic_register_tick()".to_string());

    let file_name = format!("{}_behavior.py", graph.id);
    Ok(TranspileOutput {
        target: TARGET_PYTHON_BPY.to_string(),
        artifacts: vec![EmittedArtifact {
            path: file_name,
            content: lines.join("\n"),
            line_map: Some(line_map),
        }],
    })
}

fn bind_input_data(
    node: &atomic_graph::VplNode,
    data_in: &HashMap<(String, String), (String, String)>,
    lines: &mut Vec<String>,
) {
    let ir_val = match &node.ir {
        Some(v) => v,
        None => return,
    };
    let Ok(ir) = serde_json::from_value::<NodeIr>(ir_val.clone()) else {
        return;
    };
    for prop in &ir.properties {
        if let Some(setter) = &prop.setter_port_id {
            let key = (node.node_id.clone(), setter.clone());
            if let Some((src_node, src_port)) = data_in.get(&key) {
                let dst = slot_key(&node.node_id, setter);
                lines.push(format!(
                    "    env[{dst:?}] = _atomic_resolve_slot({src_node:?}, {src_port:?}, env)"
                ));
            }
        }
    }
}

fn resolve_arg(
    name: &str,
    node_id: &str,
    data_in: &HashMap<(String, String), (String, String)>,
    ir: &NodeIr,
) -> Result<String, TranspileError> {
    if name.starts_with('"') {
        return Ok(name.to_string());
    }
    for prop in &ir.properties {
        if prop.member_id == name {
            if let Some(setter) = &prop.setter_port_id {
                let k = (node_id.to_string(), setter.clone());
                if data_in.contains_key(&k) {
                    return Ok(format!(
                        "_atomic_resolve_slot({node_id:?}, {setter:?}, env)"
                    ));
                }
            }
        }
    }
    if name == "object" || name == "amplitude" {
        for prop in &ir.properties {
            if prop.member_id == name {
                if let Some(setter) = &prop.setter_port_id {
                    return Ok(format!(
                        "_atomic_resolve_slot({node_id:?}, {setter:?}, env)"
                    ));
                }
            }
        }
    }
    Ok(name.to_string())
}