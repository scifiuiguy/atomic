use crate::glb_mesh::GlbMesh;
use anyhow::{Context, Result};
use std::path::Path;

/// Vertical field of view (radians); slightly narrow for a tighter product shot.
const FOV_Y: f32 = 0.72;

pub fn render_cluster(
    meshes: &[(&GlbMesh, [f32; 3])],
    width: u32,
    height: u32,
    yaw: f32,
    zoom: f32,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let mut color = vec![0u8; w * h * 4];
    let mut depth = vec![f32::INFINITY; w * h];

    let (center, radius) = cluster_bounding_sphere(meshes);
    let aspect = width as f32 / height as f32;
    let zoom = zoom.clamp(0.5, 3.0);
    let dist = camera_distance(radius, aspect, FOV_Y, 1.08) / zoom;

    let (sy, cy) = yaw.sin_cos();
    let eye = [
        center[0] + sy * dist,
        center[1] + radius * 0.85,
        center[2] + cy * dist,
    ];
    let target = center;
    let up = [0.0, 1.0, 0.0];

    for (mesh, offset) in meshes {
        draw_mesh(
            &mut color,
            &mut depth,
            mesh,
            *offset,
            eye,
            target,
            up,
            FOV_Y,
            w,
            h,
        );
    }

  // Dark gradient background
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if depth[y * w + x] == f32::INFINITY {
                let t = y as f32 / h as f32;
                color[i] = (18.0 + t * 20.0) as u8;
                color[i + 1] = (22.0 + t * 25.0) as u8;
                color[i + 2] = (32.0 + t * 35.0) as u8;
                color[i + 3] = 255;
            }
        }
    }

    color
}

fn cluster_bounding_sphere(meshes: &[(&GlbMesh, [f32; 3])]) -> ([f32; 3], f32) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for (mesh, offset) in meshes {
        for p in &mesh.positions {
            for i in 0..3 {
                let v = p[i] + offset[i];
                min[i] = min[i].min(v);
                max[i] = max[i].max(v);
            }
        }
    }
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let mut radius = 0.0f32;
    for (mesh, offset) in meshes {
        for p in &mesh.positions {
            let q = [p[0] + offset[0], p[1] + offset[1], p[2] + offset[2]];
            let d = ((q[0] - center[0]).powi(2)
                + (q[1] - center[1]).powi(2)
                + (q[2] - center[2]).powi(2))
            .sqrt();
            radius = radius.max(d);
        }
    }
    (center, radius.max(1e-4))
}

fn camera_distance(radius: f32, aspect: f32, fovy: f32, padding: f32) -> f32 {
    let half_y = fovy / 2.0;
    let half_x = (half_y.tan() * aspect).atan();
    let dist_y = radius / half_y.tan();
    let dist_x = radius / half_x.tan();
    dist_x.max(dist_y) * padding
}

fn draw_mesh(
    color: &mut [u8],
    depth: &mut [f32],
    mesh: &GlbMesh,
    offset: [f32; 3],
    eye: [f32; 3],
    target: [f32; 3],
    up: [f32; 3],
    fovy: f32,
    w: usize,
    h: usize,
) {
    let view = look_at(eye, target, up);
    let aspect = w as f32 / h as f32;
    let far = (eye[0] - target[0]).hypot(eye[2] - target[2]).max(eye[1] - target[1]) + 2.0;
    let proj = perspective(fovy, aspect, 0.02, far.max(5.0));
    let light = normalize([0.4, 0.8, 0.3]);

    for tri in mesh.indices.chunks(3) {
        if tri.len() < 3 {
            continue;
        }
        let mut ndc = [[0f32; 3]; 3];
        for (j, &idx) in tri.iter().enumerate() {
            let mut p = mesh.positions[idx as usize];
            p[0] += offset[0];
            p[1] += offset[1];
            p[2] += offset[2];
            let v = transform_point(mul_mat4(proj, view), p);
            ndc[j] = v;
        }
        let normal = face_normal(ndc[0], ndc[1], ndc[2]);
        let ndotl = (dot(normal, light) * 0.65 + 0.35).clamp(0.0, 1.0);
        raster_tri(color, depth, ndc, mesh.color, ndotl, w, h);
    }
}

fn raster_tri(
    color: &mut [u8],
    depth: &mut [f32],
    v: [[f32; 3]; 3],
    base: [f32; 4],
    shade: f32,
    w: usize,
    h: usize,
) {
    let pts: Vec<[f32; 2]> = v
        .iter()
        .map(|p| [(p[0] * 0.5 + 0.5) * w as f32, (-p[1] * 0.5 + 0.5) * h as f32])
        .collect();
    let minx = pts.iter().map(|p| p[0].floor() as i32).min().unwrap().clamp(0, w as i32 - 1);
    let maxx = pts.iter().map(|p| p[0].ceil() as i32).max().unwrap().clamp(0, w as i32 - 1);
    let miny = pts.iter().map(|p| p[1].floor() as i32).min().unwrap().clamp(0, h as i32 - 1);
    let maxy = pts.iter().map(|p| p[1].ceil() as i32).max().unwrap().clamp(0, h as i32 - 1);

    for y in miny..=maxy {
        for x in minx..=maxx {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let bc = barycentric(&pts[0], &pts[1], &pts[2], p);
            if bc[0] >= 0.0 && bc[1] >= 0.0 && bc[2] >= 0.0 {
                let z = bc[0] * v[0][2] + bc[1] * v[1][2] + bc[2] * v[2][2];
                let idx = y as usize * w + x as usize;
                if z < depth[idx] {
                    depth[idx] = z;
                    let a = (base[3] * 255.0) as u8;
                    let r = (base[0] * shade * 255.0) as u8;
                    let g = (base[1] * shade * 255.0) as u8;
                    let b = (base[2] * shade * 255.0) as u8;
                    let i = idx * 4;
                    blend_px(&mut color[i..i + 4], r, g, b, a);
                }
            }
        }
    }
}

fn blend_px(dst: &mut [u8], r: u8, g: u8, b: u8, a: u8) {
    let af = a as f32 / 255.0;
    let inv = 1.0 - af;
    dst[0] = (r as f32 * af + dst[0] as f32 * inv) as u8;
    dst[1] = (g as f32 * af + dst[1] as f32 * inv) as u8;
    dst[2] = (b as f32 * af + dst[2] as f32 * inv) as u8;
    dst[3] = 255;
}

fn barycentric(a: &[f32; 2], b: &[f32; 2], c: &[f32; 2], p: [f32; 2]) -> [f32; 3] {
    let v0 = [b[0] - a[0], b[1] - a[1]];
    let v1 = [c[0] - a[0], c[1] - a[1]];
    let v2 = [p[0] - a[0], p[1] - a[1]];
    let d00 = dot2(v0, v0);
    let d01 = dot2(v0, v1);
    let d11 = dot2(v1, v1);
    let d20 = dot2(v2, v0);
    let d21 = dot2(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-8 {
        return [-1.0, -1.0, -1.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    let u = 1.0 - v - w;
    [u, v, w]
}

fn dot2(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    normalize([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l < 1e-6 {
        return [0.0, 1.0, 0.0];
    }
    [v[0] / l, v[1] / l, v[2] / l]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn mul_mat4(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut o = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            o[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

fn transform_point(m: [[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    let x = m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3];
    let y = m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3];
    let z = m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3];
    let w = m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3];
    [x / w, y / w, z / w]
}

fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> [[f32; 4]; 4] {
    let f = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
    let s = normalize([
        f[1] * up[2] - f[2] * up[1],
        f[2] * up[0] - f[0] * up[2],
        f[0] * up[1] - f[1] * up[0],
    ]);
    let u = [
        s[1] * f[2] - s[2] * f[1],
        s[2] * f[0] - s[0] * f[2],
        s[0] * f[1] - s[1] * f[0],
    ];
    [
        [s[0], s[1], s[2], -dot(s, eye)],
        [u[0], u[1], u[2], -dot(u, eye)],
        [-f[0], -f[1], -f[2], dot(f, eye)],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> [[f32; 4]; 4] {
    let f = 1.0 / (fovy / 2.0).tan();
    [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
        [0.0, 0.0, -1.0, 0.0],
    ]
}

pub fn write_png(path: &Path, rgba: &[u8], width: u32, height: u32) -> Result<()> {
    let file = std::fs::File::create(path).with_context(|| path.display().to_string())?;
    let w = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().context("png header")?;
    writer.write_image_data(rgba).context("png data")?;
    Ok(())
}