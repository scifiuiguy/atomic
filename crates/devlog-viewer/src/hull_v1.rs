//! `hull_v1` instance frame + halo port domes (NODE_VISUAL_MODEL).

use atomic_graph::{Pole, PortEntry, PortRole, Ring, VplNode};
use std::f32::consts::TAU;

pub struct HullFrame {
    pub lines: Vec<LineSeg>,
    pub domes: Vec<Dome>,
}

#[derive(Clone, Copy)]
pub struct LineSeg {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub color: [f32; 4],
}

#[derive(Clone)]
pub struct Dome {
    pub center: [f32; 3],
    pub radius: f32,
    pub color: [f32; 4],
}

pub const HULL_HALF_H: f32 = 0.065;
/// Property / return halo — nearer the cylinder axis than the invoke halo.
const RING_OUTER: f32 = 0.034;
/// Method invoke / side-effect halo — farther out.
const RING_INNER: f32 = 0.052;
pub const RING_Y_OFF: f32 = 0.008;

/// Uniform scale for class origami inside `hull_v1` (cluster static preview).
pub const INSTANCE_CORE_SCALE: f32 = 3.0;
/// Vertical clearance between core bounds and inner halo planes.
pub const CORE_MARGIN_Y: f32 = 0.01;

pub fn build_hull_v1(node: &VplNode) -> HullFrame {
    let mut lines = Vec::new();
    let chrome = [0.55, 0.62, 0.72, 0.85];
    let top_y = HULL_HALF_H;
    let bot_y = -HULL_HALF_H;

    // Open cylinder: halo rings only — no vertical struts (those read as false splines in static cluster LOD).
    ring_circle(&mut lines, top_y, RING_OUTER, chrome);
    ring_circle(&mut lines, top_y - RING_Y_OFF, RING_INNER, chrome);
    ring_circle(&mut lines, bot_y, RING_OUTER, chrome);
    ring_circle(&mut lines, bot_y + RING_Y_OFF, RING_INNER, chrome);

    let domes = port_domes(&node.port_manifest);
    HullFrame { lines, domes }
}

fn ring_circle(lines: &mut Vec<LineSeg>, y: f32, r: f32, color: [f32; 4]) {
    let segs = 24;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32 * TAU;
        let t1 = (i + 1) as f32 / segs as f32 * TAU;
        lines.push(LineSeg {
            a: [t0.cos() * r, y, t0.sin() * r],
            b: [t1.cos() * r, y, t1.sin() * r],
            color,
        });
    }
}

fn port_domes(ports: &[PortEntry]) -> Vec<Dome> {
    use Pole::*;
    use Ring::*;
    let mut groups: std::collections::HashMap<(Pole, Ring), Vec<&PortEntry>> =
        std::collections::HashMap::new();
    for p in ports {
        if p.role == PortRole::ExecIn || p.role == PortRole::ExecOut {
            continue;
        }
        groups.entry((p.pole, p.ring)).or_default().push(p);
    }

    let mut domes = Vec::new();
    for ((pole, ring), group) in groups {
        let n = group.len().max(1);
        let r_ring = match ring {
            Outer => RING_OUTER,
            Inner => RING_INNER,
            Center => 0.0,
        };
        let y_base = match pole {
            Top => HULL_HALF_H - if ring == Inner { RING_Y_OFF } else { 0.0 },
            Bottom => -HULL_HALF_H + if ring == Inner { RING_Y_OFF } else { 0.0 },
        };
        let dome_r = 0.007;
        for (i, port) in group.iter().enumerate() {
            let ang = (i as f32 + 0.5) / n as f32 * TAU;
            let c = port_color(port.role);
            domes.push(Dome {
                center: [ang.cos() * r_ring, y_base, ang.sin() * r_ring],
                radius: dome_r,
                color: c,
            });
        }
    }

    for p in ports {
        if p.role == PortRole::ExecIn || p.role == PortRole::ExecOut {
            let y = if p.pole == Top {
                HULL_HALF_H
            } else {
                -HULL_HALF_H
            };
            domes.push(Dome {
                center: [0.0, y, 0.0],
                radius: 0.009,
                color: [0.95, 0.75, 0.2, 0.95],
            });
        }
    }
    domes
}

fn port_color(role: PortRole) -> [f32; 4] {
    match role {
        PortRole::PropertySetIn => [0.45, 0.85, 0.55, 0.9],
        PortRole::PropertyGetOut => [0.5, 0.7, 0.95, 0.9],
        PortRole::MethodInvokeIn => [0.85, 0.55, 0.95, 0.9],
        PortRole::MethodReturnOut => [0.55, 0.85, 0.95, 0.9],
        PortRole::MethodSideOut => [0.95, 0.6, 0.45, 0.9],
        PortRole::ExecIn | PortRole::ExecOut => [0.95, 0.75, 0.2, 0.95],
    }
}

pub fn append_dome_mesh(out_pos: &mut Vec<[f32; 3]>, out_idx: &mut Vec<u32>, center: [f32; 3], radius: f32) {
    let base = out_pos.len() as u32;
    let segments = 8;
    out_pos.push([center[0], center[1] + radius, center[2]]);
    for i in 0..segments {
        let t = i as f32 / segments as f32 * TAU;
        out_pos.push([
            center[0] + t.cos() * radius,
            center[1],
            center[2] + t.sin() * radius,
        ]);
    }
    for i in 0..segments {
        let a = base + 1 + i as u32;
        let b = base + 1 + ((i + 1) % segments) as u32;
        out_idx.extend([base, a, b]);
    }
}