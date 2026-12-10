//! Semantic low-poly **class icon** bodies (readable silhouettes per `symbol_id`).

/// Forma expression for the solid before `rot` / `mat`.
pub fn icon_body(symbol_id: &str, scale: f32, bevel: f32, bevel_segs: i32) -> String {
    let s = scale;
    let exact = match symbol_id {
        "WheelSuspensionController" => Some(format!(
            "torus({:.5}, {:.5})",
            0.03 * s,
            0.009 * s
        )),
        "RoverDrivetrain" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.09 * s,
            0.022 * s,
            0.04 * s,
        )),
        "VehiclePhysicsFacade" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.06 * s,
            0.038 * s,
            0.018 * s,
        )),
        "BlenderSceneBinding" => Some(format!("sphere({:.5})", 0.032 * s)),
        "AgentLayoutCluster" => Some(format!(
            "cyl({:.5}, {:.5}, segs=8)",
            0.026 * s,
            0.04 * s
        )),
        "TelemetryPulseGraph" => Some(format!(
            "cone({:.5}, {:.5}, {:.5})",
            0.008 * s,
            0.028 * s,
            0.045 * s
        )),
        "UniversalIRModule" => hex_prism(s),
        "SplinePathConstraint" => Some(format!(
            "tube([(-0.04*{s:.5},0,0),(0,0.02*{s:.5},0.02*{s:.5}),(0.04*{s:.5},0,0)], r={:.5})",
            0.007 * s
        )),
        "InventorySlotComponent" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs=1)",
            0.05 * s,
            0.008 * s,
            0.035 * s,
        )),
        "QuestStreamViewport" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.07 * s,
            0.04 * s,
            0.012 * s,
        )),
        "IrSmokeSensor" => Some(format!(
            "cyl({:.5}, {:.5}, segs=6)",
            0.02 * s,
            0.038 * s
        )),
        "IrSmokeActuator" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.028 * s,
            0.036 * s,
            0.028 * s,
        )),
        "OnTick" => Some(format!(
            "cone({:.5}, {:.5}, {:.5})",
            0.018 * s,
            0.004 * s,
            0.035 * s
        )),
        "Log" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs=1)",
            0.04 * s,
            0.03 * s,
            0.012 * s,
        )),
        "GetObject" => Some(format!("sphere({:.5})", 0.028 * s)),
        "PingPongScale" => Some(format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(all, {bevel:.5}, segs=1)",
            0.025 * s,
            0.025 * s,
            0.025 * s,
        )),
        _ => None,
    };
    if let Some(b) = exact {
        return b;
    }

    keyword_body(symbol_id, s, bevel, bevel_segs)
}

fn hex_prism(s: f32) -> Option<String> {
    let r = 0.032 * s;
    Some(format!(
        "extrude2d([({r:.5},0),({:.5},{:.5}),({:.5},{:.5}),(-{r:.5},0),({:.5},{:.5}),({:.5},{:.5})], z0={:.5}, z1={:.5})",
        r * 0.5,
        r * 0.866,
        -r * 0.5,
        r * 0.866,
        -r * 0.5,
        -r * 0.866,
        r * 0.5,
        -r * 0.866,
        -0.02 * s,
        0.02 * s,
    ))
}

fn keyword_body(symbol_id: &str, s: f32, bevel: f32, bevel_segs: i32) -> String {
    let id = symbol_id.to_ascii_lowercase();
    if id.contains("wheel") || id.contains("torus") || id.contains("drive") {
        return format!("torus({:.5}, {:.5})", 0.028 * s, 0.008 * s);
    }
    if id.contains("sphere") || id.contains("object") || id.contains("scene") {
        return format!("sphere({:.5})", 0.03 * s);
    }
    if id.contains("spline") || id.contains("path") || id.contains("wire") {
        return format!(
            "tube([(-0.035*{s:.5},0,0),(0,0.015*{s:.5},0),(0.035*{s:.5},0,0)], r={:.5})",
            0.006 * s
        );
    }
    if id.contains("viewport") || id.contains("stream") || id.contains("display") {
        return format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.065 * s,
            0.038 * s,
            0.01 * s,
        );
    }
    if id.contains("slot") || id.contains("inventory") {
        return format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs=1)",
            0.045 * s,
            0.008 * s,
            0.03 * s,
        );
    }
    if id.contains("pulse") || id.contains("tick") || id.contains("telemetry") {
        return format!(
            "cone({:.5}, {:.5}, {:.5})",
            0.01 * s,
            0.026 * s,
            0.04 * s
        );
    }
    if id.contains("cluster") || id.contains("layout") || id.contains("agent") {
        return format!(
            "cyl({:.5}, {:.5}, segs=7)",
            0.024 * s,
            0.038 * s
        );
    }
    if id.contains("ir") || id.contains("module") {
        return hex_prism(s).unwrap();
    }
    let h = crate::style::symbol_hash_u64(symbol_id);
    let variant = h % 4;
    match variant {
        0 => format!(
            "box({:.5}, {:.5}, {:.5}) | bevel(vertical, {bevel:.5}, segs={bevel_segs})",
            0.032 * s,
            0.04 * s,
            0.026 * s
        ),
        1 => format!(
            "cyl({:.5}, {:.5}, segs={})",
            0.022 * s,
            0.042 * s,
            6 + (h % 3) as i32
        ),
        2 => hex_prism(s).unwrap(),
        _ => format!(
            "cone({:.5}, {:.5}, {:.5})",
            0.022 * s,
            0.006 * s,
            0.038 * s
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::icon_body;

    #[test]
    fn hero_symbols_get_distinct_archetypes() {
        let heroes = [
            "WheelSuspensionController",
            "RoverDrivetrain",
            "VehiclePhysicsFacade",
            "BlenderSceneBinding",
            "TelemetryPulseGraph",
        ];
        let bodies: Vec<_> = heroes
            .iter()
            .map(|s| icon_body(s, 1.0, 0.008, 2))
            .collect();
        for i in 0..bodies.len() {
            for j in (i + 1)..bodies.len() {
                assert_ne!(bodies[i], bodies[j], "{} vs {}", heroes[i], heroes[j]);
            }
        }
    }
}