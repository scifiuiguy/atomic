use anyhow::{anyhow, Result};
use std::path::Path;

#[derive(Clone)]
pub struct GlbMesh {
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub color: [f32; 4],
}

pub fn load_glb(path: &Path) -> Result<GlbMesh> {
    let data = std::fs::read(path)?;
    let (json, bin) = parse_glb(&data)?;
    let root: serde_json::Value = serde_json::from_slice(&json)?;
    let bin = bin.ok_or_else(|| anyhow!("missing bin"))?;
    let accessors = root["accessors"].as_array().context("accessors")?;
    let views = root["bufferViews"].as_array().context("bufferViews")?;
    let meshes = root["meshes"].as_array().context("meshes")?;
    let materials = root["materials"].as_array();

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut color = [0.6, 0.75, 0.9, 0.55];

    for mesh in meshes {
        for prim in mesh["primitives"].as_array().unwrap_or(&Vec::new()) {
            let mat_i = prim["material"].as_u64().unwrap_or(0) as usize;
            if let Some(mats) = materials {
                if let Some(mat) = mats.get(mat_i) {
                    color = material_color(mat);
                }
            }
            let pos_i = prim["attributes"]["POSITION"].as_u64().unwrap() as usize;
            let idx_i = prim["indices"].as_u64().map(|v| v as usize);
            let pos = read_vec3_access(accessors, views, &bin, pos_i)?;
            let base = positions.len() as u32;
            let mesh_idx = idx_i
                .map(|i| read_indices(accessors, views, &bin, i))
                .transpose()?
                .unwrap_or_else(|| (0..pos.len() as u32).collect());
            positions.extend(pos);
            indices.extend(mesh_idx.into_iter().map(|i| i + base));
        }
    }

    Ok(GlbMesh {
        positions,
        indices,
        color,
    })
}

fn material_color(mat: &serde_json::Value) -> [f32; 4] {
    mat["pbrMetallicRoughness"]["baseColorFactor"]
        .as_array()
        .map(|a| {
            [
                a[0].as_f64().unwrap_or(0.7) as f32,
                a[1].as_f64().unwrap_or(0.7) as f32,
                a[2].as_f64().unwrap_or(0.8) as f32,
                a.get(3).and_then(|v| v.as_f64()).unwrap_or(0.55) as f32,
            ]
        })
        .unwrap_or([0.6, 0.75, 0.9, 0.55])
}

use anyhow::Context;

fn read_vec3_access(
    accessors: &[serde_json::Value],
    views: &[serde_json::Value],
    bin: &[u8],
    idx: usize,
) -> Result<Vec<[f32; 3]>> {
    let acc = &accessors[idx];
    let count = acc["count"].as_u64().unwrap() as usize;
    let bv = acc["bufferView"].as_u64().unwrap() as usize;
    let offset = acc["byteOffset"].as_u64().unwrap_or(0) as usize
        + views[bv]["byteOffset"].as_u64().unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = offset + i * 12;
        out.push([
            f32::from_le_bytes(bin[o..o + 4].try_into()?),
            f32::from_le_bytes(bin[o + 4..o + 8].try_into()?),
            f32::from_le_bytes(bin[o + 8..o + 12].try_into()?),
        ]);
    }
    Ok(out)
}

fn read_indices(
    accessors: &[serde_json::Value],
    views: &[serde_json::Value],
    bin: &[u8],
    idx: usize,
) -> Result<Vec<u32>> {
    let acc = &accessors[idx];
    let count = acc["count"].as_u64().unwrap() as usize;
    let bv = acc["bufferView"].as_u64().unwrap() as usize;
    let offset = acc["byteOffset"].as_u64().unwrap_or(0) as usize
        + views[bv]["byteOffset"].as_u64().unwrap_or(0) as usize;
    let ct = acc["componentType"].as_u64().unwrap();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let v = match ct {
            5123 => u16::from_le_bytes(bin[offset + i * 2..offset + i * 2 + 2].try_into()?) as u32,
            5125 => u32::from_le_bytes(bin[offset + i * 4..offset + i * 4 + 4].try_into()?),
            _ => anyhow::bail!("unsupported index type"),
        };
        out.push(v);
    }
    Ok(out)
}

fn parse_glb(data: &[u8]) -> Result<(Vec<u8>, Option<Vec<u8>>)> {
    if data.len() < 12 || &data[0..4] != b"glTF" {
        anyhow::bail!("not glb");
    }
    let mut off = 12usize;
    let mut json_chunk = None;
    let mut bin_chunk = None;
    while off + 8 <= data.len() {
        let len = u32::from_le_bytes(data[off..off + 4].try_into()?) as usize;
        let kind = u32::from_le_bytes(data[off + 4..off + 8].try_into()?);
        off += 8;
        let end = off + len;
        match kind {
            0x4E4F534A => json_chunk = Some(data[off..end].to_vec()),
            0x004E4942 => bin_chunk = Some(data[off..end].to_vec()),
            _ => {}
        }
        off = end;
    }
    Ok((json_chunk.ok_or_else(|| anyhow!("json chunk"))?, bin_chunk))
}