//! Procedural 168m x 168m terrain chunks, central jade river & waterfall mesh,
//! and GPU-animated meadow + 22 tall-grass stealth bush blade carpets (`u16` index safe!).

use crate::render::glb::{RawMesh, upload_raw_mesh};
use raylib_sys as r;
use riftwatch::world_spec::{
    BushBiome, PLAYABLE_HALF, SCENIC_HALF, WATER_SURFACE_Y, biome_industry, bush_weight_at,
    bush_zones, grass_height_at, hash2, lane_road_factor, river_center_dist, river_depth,
    terrain_normal, terrain_y, vnoise,
};

pub struct TerrainGeometry {
    pub ground_chunks: Vec<r::Model>,
    pub water_model: r::Model,
    pub grass_batches: Vec<r::Model>,
}

impl TerrainGeometry {
    pub fn build(terrain_shader: r::Shader, water_shader: r::Shader, grass_shader: r::Shader) -> Self {
        let ground_chunks = build_ground_chunks(terrain_shader);
        let water_model = build_water_model(water_shader);
        let grass_batches = build_grass_batches(grass_shader);
        Self {
            ground_chunks,
            water_model,
            grass_batches,
        }
    }

    pub fn unload(self) {
        unsafe {
            for m in self.ground_chunks {
                r::UnloadModel(m);
            }
            r::UnloadModel(self.water_model);
            for m in self.grass_batches {
                r::UnloadModel(m);
            }
        }
    }
}

fn build_ground_chunks(shader: r::Shader) -> Vec<r::Model> {
    // 4 quadrants of 80x80 cells = 160x160 total (~1.05m resolution across 168m x 168m!),
    // each chunk has 81*81 = 6,561 verts (strictly u16-safe for R36S Mali-G31!).
    let n = 80usize;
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
                    let road = lane_road_factor(x, z);
                    let (bw, _) = bush_weight_at(x, z);

                    // Approximate contact AO at ramp bases, riverbanks, and outer cliffs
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
    // Diagonal central jade river ribbon + SW Blue Fountain waterfall sheet!
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    // River grid across playable & outer gorge (-78..+78)
    let nx = 88usize;
    let nz = 88usize;
    let half = SCENIC_HALF - 4.0;
    let mut grid_idx: Vec<Option<u16>> = vec![None; (nx + 1) * (nz + 1)];

    for iz in 0..=nz {
        for ix in 0..=nx {
            let x = -half + (ix as f32 / nx as f32) * (half * 2.0);
            let z = -half + (iz as f32 / nz as f32) * (half * 2.0);
            if river_center_dist(x, z) < 12.5 {
                let d = (river_depth(x, z) / 0.72).clamp(0.0, 1.0);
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

    // SW Blue Fountain Waterfall sheet cascading down cliff behind Blue Fountain (-59, +59)
    let base = positions.len() as u16;
    let top_y = terrain_y(-57.0, 57.0) + 5.2;
    let bot_y = terrain_y(-57.0, 57.0) - 0.1;
    let w_half = 2.6;
    // Facing NE (+x, -z)
    let right = [std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2];
    let cx = -59.5;
    let cz = 59.5;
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
            normals.push([std::f32::consts::FRAC_1_SQRT_2, 0.2, -std::f32::consts::FRAC_1_SQRT_2]);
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

/// Generates wide Zelda/element-style curved grass blades for BOTH:
/// 1) Ordinary ankle-high meadow tufts across the 128m valley, and
/// 2) Dense shoulder-high (`1.35..1.65m`) blades inside ALL 22 MOBA stealth bushes!
fn build_grass_batches(shader: r::Shader) -> Vec<r::Model> {
    struct BatchBuilder {
        pos: Vec<[f32; 3]>,
        norm: Vec<[f32; 3]>,
        uv: Vec<[f32; 2]>,
        col: Vec<[u8; 4]>,
        idx: Vec<u16>,
    }
    impl BatchBuilder {
        fn new() -> Self {
            Self {
                pos: Vec::new(),
                norm: Vec::new(),
                uv: Vec::new(),
                col: Vec::new(),
                idx: Vec::new(),
            }
        }
        #[allow(clippy::too_many_arguments)]
        fn push_blade(
            &mut self,
            rx: f32,
            ry: f32,
            rz: f32,
            height: f32,
            width: f32,
            yaw: f32,
            lean: f32,
            seed: f32,
            rgb: [u8; 3],
            is_stealth: bool,
        ) {
            // 5-vertex curved ribbon blade (2 quads + pointed tip = 3 triangles)
            let base = self.pos.len() as u16;
            let (s, c) = yaw.sin_cos();
            let side_x = c;
            let side_z = -s;
            let lean_x = s * lean * height;
            let lean_z = c * lean * height;
            let alpha = if is_stealth { 255 } else { 0 };
            let col = [rgb[0], rgb[1], rgb[2], alpha];
            let root_attr = [rx, seed, rz];

            // Row 0 (root, y=0)
            self.pos.push([rx - side_x * width, ry - 0.04, rz - side_z * width]);
            self.pos.push([rx + side_x * width, ry - 0.04, rz + side_z * width]);
            self.uv.push([0.0, height]);
            self.uv.push([0.0, height]);
            self.norm.push(root_attr);
            self.norm.push(root_attr);
            self.col.push(col);
            self.col.push(col);

            // Row 1 (mid, along=0.52)
            let w1 = width * 0.68;
            let mx = rx + lean_x * 0.35;
            let my = ry + height * 0.54;
            let mz = rz + lean_z * 0.35;
            self.pos.push([mx - side_x * w1, my, mz - side_z * w1]);
            self.pos.push([mx + side_x * w1, my, mz + side_z * w1]);
            self.uv.push([0.52, height]);
            self.uv.push([0.52, height]);
            self.norm.push(root_attr);
            self.norm.push(root_attr);
            self.col.push(col);
            self.col.push(col);

            // Row 2 (pointed tip, along=1.0)
            self.pos.push([rx + lean_x, ry + height, rz + lean_z]);
            self.uv.push([1.0, height]);
            self.norm.push(root_attr);
            self.col.push(col);

            // Double-sided triangles so camera views blades cleanly from every orbit angle
            self.idx.extend_from_slice(&[
                base, base + 1, base + 2,
                base + 1, base + 3, base + 2,
                base + 2, base + 3, base + 4,
                // Backface
                base, base + 2, base + 1,
                base + 1, base + 2, base + 3,
                base + 2, base + 4, base + 3,
            ]);
        }
        fn finish(self, shader: r::Shader) -> r::Model {
            let raw = RawMesh {
                positions: self.pos,
                normals: self.norm,
                uvs: self.uv,
                indices: self.idx,
            };
            let mesh = upload_raw_mesh(&raw, Some(&self.col));
            unsafe {
                let model = r::LoadModelFromMesh(mesh);
                (*model.materials).shader = shader;
                model
            }
        }
    }

    let mut batches = Vec::new();
    let mut cur = BatchBuilder::new();
    let flush_if_full = |cur: &mut BatchBuilder, batches: &mut Vec<r::Model>| {
        if cur.pos.len() >= 58_000 {
            let finished = std::mem::replace(cur, BatchBuilder::new());
            batches.push(finished.finish(shader));
        }
    };

    // 1. Ordinary ankle-high meadow tufts across playable valley (step 1.55m)
    let step = 1.55f32;
    let mut gx = -PLAYABLE_HALF + 2.0;
    while gx <= PLAYABLE_HALF - 2.0 {
        let mut gz = -PLAYABLE_HALF + 2.0;
        while gz <= PLAYABLE_HALF - 2.0 {
            let jx = (hash2(gx * 1.3, gz * 2.1) - 0.5) * 1.2;
            let jz = (hash2(gx * 2.7, gz * 1.7) - 0.5) * 1.2;
            let x = gx + jx;
            let z = gz + jz;
            let gh = grass_height_at(x, z);
            if gh > 0.14 && gh < 0.60 {
                let y = terrain_y(x, z);
                let ind = biome_industry(x, z);
                let p_n = vnoise(x * 0.12, z * 0.12);
                let r_c = (78.0 + 38.0 * p_n) * (1.0 - ind) + (152.0 + 28.0 * p_n) * ind;
                let g_c = (138.0 + 44.0 * p_n) * (1.0 - ind) + (116.0 + 22.0 * p_n) * ind;
                let b_c = (52.0 + 18.0 * p_n) * (1.0 - ind) + (58.0 + 14.0 * p_n) * ind;
                let rgb = [r_c as u8, g_c as u8, b_c as u8];
                // 2 crossed blades per meadow tuft
                for k in 0..2 {
                    let seed = hash2(x + k as f32 * 9.1, z - k as f32 * 5.3);
                    cur.push_blade(
                        x,
                        y,
                        z,
                        gh * (0.85 + 0.35 * seed),
                        0.085,
                        seed * std::f32::consts::TAU,
                        0.28 + 0.18 * seed,
                        seed,
                        rgb,
                        false,
                    );
                }
                flush_if_full(&mut cur, &mut batches);
            }
            gz += step;
        }
        gx += step;
    }

    // 2. Dense shoulder-high (`1.35..1.65m`) MOBA Tall-Grass Stealth Bushes across all 22 zones!
    for b in bush_zones() {
        let (s, c) = b.yaw.sin_cos();
        let count = 340usize;
        for i in 0..count {
            let fi = i as f32;
            let u = hash2(fi * 1.7 + b.id as f32 * 13.3, fi * 2.3);
            let v = hash2(fi * 3.1, fi * 1.1 + b.id as f32 * 7.7);
            // Uniform disk sampling inside bush stadium
            let rad = u.sqrt() * 0.96;
            let ang = v * std::f32::consts::TAU;
            let lx = rad * ang.cos() * b.half_w;
            let lz = rad * ang.sin() * b.half_d;
            let x = b.center.x + lx * c - lz * s;
            let z = b.center.z + lx * s + lz * c;
            if river_depth(x, z) > 0.12 {
                continue;
            }
            let y = terrain_y(x, z);
            let edge_taper = 1.0 - 0.25 * (rad * rad);
            let seed = hash2(x * 3.7, z * 4.3);
            let height = (1.32 + 0.36 * seed) * edge_taper;
            let rgb = match b.biome {
                BushBiome::BlueForest => [
                    (54.0 + 28.0 * seed) as u8,
                    (128.0 + 42.0 * seed) as u8,
                    (52.0 + 22.0 * seed) as u8,
                ],
                BushBiome::RiverReed => [
                    (46.0 + 26.0 * seed) as u8,
                    (136.0 + 38.0 * seed) as u8,
                    (86.0 + 28.0 * seed) as u8,
                ],
                BushBiome::RedDryReed => [
                    (156.0 + 36.0 * seed) as u8,
                    (104.0 + 28.0 * seed) as u8,
                    (50.0 + 18.0 * seed) as u8,
                ],
            };
            cur.push_blade(
                x,
                y,
                z,
                height,
                0.135,
                seed * std::f32::consts::TAU,
                0.32 + 0.22 * (1.0 - seed),
                seed,
                rgb,
                true,
            );
            flush_if_full(&mut cur, &mut batches);
        }
    }

    if !cur.pos.is_empty() {
        batches.push(cur.finish(shader));
    }
    batches
}
