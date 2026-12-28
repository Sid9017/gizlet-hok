//! Procedural `232m x 232m` terrain chunks (`176m x 176m` playable + scenic canyon rim)
//! and central diagonal jade river & Blue Fountain waterfall meshes (`u16` index safe!).
//!
//! Dense `306 blades/m²` instanced velvet grass + 22 MOBA tall-grass stealth bushes are rendered
//! by `render::meadow::Meadow` so terrain and 3D grass share the exact same painted carpet & patch maps.

use crate::render::glb::{RawMesh, upload_raw_mesh};
use raylib_sys as r;
use riftwatch::world_spec::{
    SCENIC_HALF, WATER_SURFACE_Y, biome_industry, bush_weight_at, river_center_dist, river_depth,
    road_wear_at, terrain_normal, terrain_y,
};

pub struct TerrainGeometry {
    pub ground_chunks: Vec<r::Model>,
    pub water_model: r::Model,
}

impl TerrainGeometry {
    pub fn build(terrain_shader: r::Shader, water_shader: r::Shader) -> Self {
        let ground_chunks = build_ground_chunks(terrain_shader);
        let water_model = build_water_model(water_shader);
        Self {
            ground_chunks,
            water_model,
        }
    }

    pub fn unload(self) {
        unsafe {
            for m in self.ground_chunks {
                r::UnloadModel(m);
            }
            r::UnloadModel(self.water_model);
        }
    }
}

fn build_ground_chunks(shader: r::Shader) -> Vec<r::Model> {
    // 4 quadrants of 120x120 cells = 240x240 total (~0.96m resolution across 232m x 232m!)
    // for crisp sculpted Dota 2 sunken riverbanks and stairs (`14,641` verts/chunk, strictly u16-safe!).
    let n = 120usize;
    let half = SCENIC_HALF;
    let mut models = Vec::with_capacity(4);

    for qz in 0..2 {
        for qx in 0..2 {
            let x0 = if qx == 0 { -half } else { 0.0 };
            let z0 = if qz == 0 { -half } else { 0.0 };
            let span = half;
            let mut positions = Vec::with_capacity((n + 1) * (n + 1));
            let mut normals = Vec::with_capacity((n + 1) * (n + 1));
            let mut uvs = Vec::with_capacity((n + 1) * (n + 1));
            let mut colors = Vec::with_capacity((n + 1) * (n + 1));

            for iz in 0..=n {
                for ix in 0..=n {
                    let fx = ix as f32 / n as f32;
                    let fz = iz as f32 / n as f32;
                    let x = x0 + fx * span;
                    let z = z0 + fz * span;
                    let y = terrain_y(x, z);
                    let norm = terrain_normal(x, z);

                    let ind = biome_industry(x, z);
                    let road = road_wear_at(x, z);
                    let (bw, _) = bush_weight_at(x, z);

                    let h_avg = 0.25
                        * (terrain_y(x + 1.8, z)
                            + terrain_y(x - 1.8, z)
                            + terrain_y(x, z + 1.8)
                            + terrain_y(x, z - 1.8));
                    let concavity = (h_avg - y).max(0.0);
                    let ao = (1.0 - concavity * 0.28).clamp(0.55, 1.0);

                    positions.push([x, y, z]);
                    normals.push(norm);
                    uvs.push([x / 16.0, z / 16.0]);
                    colors.push([
                        (ind * 255.0) as u8,
                        (road * 255.0) as u8,
                        (bw * 255.0) as u8,
                        (ao * 255.0) as u8,
                    ]);
                }
            }

            let mut indices = Vec::with_capacity(n * n * 6);
            let stride = (n + 1) as u16;
            for iz in 0..n as u16 {
                for ix in 0..n as u16 {
                    let a = iz * stride + ix;
                    let b = a + 1;
                    let c = a + stride;
                    let d = c + 1;
                    indices.extend_from_slice(&[a, c, b, b, c, d]);
                }
            }

            let raw = RawMesh {
                positions,
                normals,
                uvs,
                indices,
            };
            let mesh = upload_raw_mesh(&raw, Some(&colors));
            unsafe {
                let model = r::LoadModelFromMesh(mesh);
                (*model.materials).shader = shader;
                models.push(model);
            }
        }
    }
    models
}

fn build_water_model(shader: r::Shader) -> r::Model {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    // Central diagonal sunken river ribbon extending cleanly past shoreline so Beer-Lambert alpha fades to 0.0!
    let nx = 140usize;
    let nz = 140usize;
    let half = SCENIC_HALF - 4.0;
    let mut grid_idx: Vec<Option<u16>> = vec![None; (nx + 1) * (nz + 1)];

    for iz in 0..=nz {
        for ix in 0..=nx {
            let x = -half + (ix as f32 / nx as f32) * (half * 2.0);
            let z = -half + (iz as f32 / nz as f32) * (half * 2.0);
            if river_center_dist(x, z) < 16.5 {
                let d = (river_depth(x, z) / 1.20).clamp(0.0, 1.0);
                let id = positions.len() as u16;
                grid_idx[iz * (nx + 1) + ix] = Some(id);
                positions.push([x, WATER_SURFACE_Y, z]);
                normals.push([0.0, 1.0, 0.0]);
                uvs.push([x * 0.1, z * 0.1]);
                colors.push([(d * 255.0) as u8, 0, 255, 255]);
            }
        }
    }
    for iz in 0..nz {
        for ix in 0..nx {
            let a = grid_idx[iz * (nx + 1) + ix];
            let b = grid_idx[iz * (nx + 1) + ix + 1];
            let c = grid_idx[(iz + 1) * (nx + 1) + ix];
            let d = grid_idx[(iz + 1) * (nx + 1) + ix + 1];
            if let (Some(a), Some(b), Some(c), Some(d)) = (a, b, c, d) {
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }

    // SW Blue Fountain Waterfall sheet cascading down cliff behind Blue Fountain (-86, +86)
    let base = positions.len() as u16;
    let top_y = terrain_y(-83.0, 83.0) + 5.6;
    let bot_y = terrain_y(-83.0, 83.0) - 0.1;
    let w_half = 2.8;
    let right = [
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ];
    let cx = -86.5;
    let cz = 86.5;
    let rows = 8usize;
    let cols = 6usize;
    for r_i in 0..=rows {
        let fv = r_i as f32 / rows as f32;
        let y = top_y + (bot_y - top_y) * fv;
        let bulge = (fv * std::f32::consts::PI).sin() * 0.75 + fv * 1.1;
        for c_i in 0..=cols {
            let fu = c_i as f32 / cols as f32;
            let lat = (fu - 0.5) * 2.0 * w_half;
            let x = cx + right[0] * lat + bulge * std::f32::consts::FRAC_1_SQRT_2;
            let z = cz + right[1] * lat - bulge * std::f32::consts::FRAC_1_SQRT_2;
            positions.push([x, y, z]);
            normals.push([
                std::f32::consts::FRAC_1_SQRT_2,
                0.2,
                -std::f32::consts::FRAC_1_SQRT_2,
            ]);
            uvs.push([fu, fv]);
            colors.push([220, 255, 255, 255]);
        }
    }
    let cs = (cols + 1) as u16;
    for r_i in 0..rows as u16 {
        for c_i in 0..cols as u16 {
            let a = base + r_i * cs + c_i;
            let b = a + 1;
            let c = a + cs;
            let d = c + 1;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let raw = RawMesh {
        positions,
        normals,
        uvs,
        indices,
    };
    let mesh = upload_raw_mesh(&raw, Some(&colors));
    unsafe {
        let model = r::LoadModelFromMesh(mesh);
        (*model.materials).shader = shader;
        model
    }
}
