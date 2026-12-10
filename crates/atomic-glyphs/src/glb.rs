use crate::style::{symbol_hash_u64, tint_for_symbol, GlyphStyle};
use crate::threeos::ThreeOsGlyphMeta;
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};

const GLB_MAGIC: &[u8; 4] = b"glTF";

pub fn inject_threeos_glyph(glb: &[u8], meta: &ThreeOsGlyphMeta) -> Result<Vec<u8>> {
    let (json_chunk, bin_chunk) = parse_glb(glb)?;
    let mut root: Value = serde_json::from_slice(&json_chunk).context("gltf json")?;

    let ext = serde_json::to_value(meta)?;
    root.as_object_mut()
        .ok_or_else(|| anyhow!("gltf root not object"))?
        .entry("extensions")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .unwrap()
        .insert("THREEOS_glyph".to_string(), ext);

    let used = root
        .as_object_mut()
        .unwrap()
        .entry("extensionsUsed")
        .or_insert_with(|| json!([]));
    let arr = used.as_array_mut().unwrap();
    if !arr.iter().any(|v| v == "THREEOS_glyph") {
        arr.push(json!("THREEOS_glyph"));
    }

    let new_json = serde_json::to_vec(&root)?;
    pack_glb(&new_json, bin_chunk.as_deref())
}

/// Low-poly icon GLB when forma is unavailable (tests / fallback).
pub fn fallback_box_glb(symbol_id: &str, style: &GlyphStyle) -> Result<Vec<u8>> {
    let tint = tint_for_symbol(symbol_id, style);
    let h = symbol_hash_u64(symbol_id);
    let scale = style.scale.max(0.35);
    let sx = 0.034 * scale * (0.9 + (h % 7) as f32 * 0.02);
    let sy = 0.042 * scale;
    let sz = 0.028 * scale * (0.85 + (h % 5) as f32 * 0.03);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    append_box(&mut positions, &mut indices, [0.0, 0.0, 0.0], [sx, sy, sz]);
    pack_colored_mesh(&positions, &indices, tint)
}

fn append_box(
    positions: &mut Vec<[f32; 3]>,
    indices: &mut Vec<u16>,
    center: [f32; 3],
    half: [f32; 3],
) {
    let base = positions.len() as u16;
    let [cx, cy, cz] = center;
    let [hx, hy, hz] = half;
    let verts: [[f32; 3]; 8] = [
        [cx - hx, cy - hy, cz - hz],
        [cx + hx, cy - hy, cz - hz],
        [cx + hx, cy + hy, cz - hz],
        [cx - hx, cy + hy, cz - hz],
        [cx - hx, cy - hy, cz + hz],
        [cx + hx, cy - hy, cz + hz],
        [cx + hx, cy + hy, cz + hz],
        [cx - hx, cy + hy, cz + hz],
    ];
    positions.extend_from_slice(&verts);
    let tri: [u16; 36] = [
        0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6, 0, 4, 5, 0, 5, 1, 2, 6, 7, 2, 7, 3, 0, 3, 7, 0, 7, 4,
        1, 5, 6, 1, 6, 2,
    ];
    for i in tri {
        indices.push(base + i);
    }
}

fn pack_colored_mesh(
    positions: &[[f32; 3]],
    indices: &[u16],
    tint: [f32; 4],
) -> Result<Vec<u8>> {
    let (min, max) = bbox(positions);
    let json = json!({
        "asset": { "version": "2.0", "generator": "atomic-glyphs-fallback-origami" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0 }],
        "meshes": [{
            "primitives": [{
                "attributes": { "POSITION": 0 },
                "indices": 1,
                "material": 0
            }]
        }],
        "materials": [{
            "alphaMode": "BLEND",
            "doubleSided": true,
            "pbrMetallicRoughness": {
                "baseColorFactor": [tint[0], tint[1], tint[2], tint[3]],
                "metallicFactor": 0.15,
                "roughnessFactor": 0.45
            }
        }],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": positions.len(),
                "type": "VEC3",
                "min": [min[0], min[1], min[2]],
                "max": [max[0], max[1], max[2]]
            },
            {
                "bufferView": 1,
                "componentType": 5123,
                "count": indices.len(),
                "type": "SCALAR"
            }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": 0, "byteLength": positions.len() * 12 },
            { "buffer": 0, "byteOffset": positions.len() * 12, "byteLength": indices.len() * 2 }
        ],
        "buffers": [{ "byteLength": positions.len() * 12 + indices.len() * 2 }]
    });
    let mut bin = Vec::with_capacity(positions.len() * 12 + indices.len() * 2);
    for p in positions {
        for c in *p {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    for i in indices {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    pack_glb(&serde_json::to_vec(&json)?, Some(&bin))
}

fn bbox(positions: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for p in positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    (min, max)
}

fn parse_glb(data: &[u8]) -> Result<(Vec<u8>, Option<Vec<u8>>)> {
    if data.len() < 12 || &data[0..4] != GLB_MAGIC {
        anyhow::bail!("not a GLB");
    }
    let mut off = 12usize;
    let mut json_chunk = None;
    let mut bin_chunk = None;
    while off + 8 <= data.len() {
        let len = u32::from_le_bytes(data[off..off + 4].try_into()?) as usize;
        let kind = u32::from_le_bytes(data[off + 4..off + 8].try_into()?);
        off += 8;
        let end = off + len;
        if end > data.len() {
            break;
        }
        match kind {
            0x4E4F534A => json_chunk = Some(data[off..end].to_vec()),
            0x004E4942 => bin_chunk = Some(data[off..end].to_vec()),
            _ => {}
        }
        off = end;
    }
    Ok((
        json_chunk.ok_or_else(|| anyhow!("missing json chunk"))?,
        bin_chunk,
    ))
}

fn pack_glb(json: &[u8], bin: Option<&[u8]>) -> Result<Vec<u8>> {
    let mut json_pad = json.to_vec();
    while json_pad.len() % 4 != 0 {
        json_pad.push(b' ');
    }
    let bin_pad = bin.map(|b| {
        let mut v = b.to_vec();
        while v.len() % 4 != 0 {
            v.push(0);
        }
        v
    });

    let total_len = 12
        + 8
        + json_pad.len()
        + bin_pad.as_ref().map(|b| 8 + b.len()).unwrap_or(0);

    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(GLB_MAGIC);
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total_len as u32).to_le_bytes());

    out.extend_from_slice(&(json_pad.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&json_pad);

    if let Some(bin_pad) = bin_pad {
        out.extend_from_slice(&(bin_pad.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x004E4942u32.to_le_bytes());
        out.extend_from_slice(&bin_pad);
    }

    Ok(out)
}

#[cfg(test)]
mod inject_tests {
    use super::*;
    use crate::style::GlyphStyle;
    use crate::threeos::ThreeOsGlyphMeta;

    #[test]
    fn threeos_extension_round_trip() {
        let glb = fallback_box_glb("AgentLayoutCluster", &GlyphStyle::default()).unwrap();
        let meta = ThreeOsGlyphMeta::for_symbol("AgentLayoutCluster", &GlyphStyle::default());
        let glyph = inject_threeos_glyph(&glb, &meta).unwrap();
        let (json, _) = parse_glb(&glyph).unwrap();
        let root: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert_eq!(
            root["extensions"]["THREEOS_glyph"]["glyph_id"].as_str().unwrap(),
            "AgentLayoutCluster"
        );
    }
}