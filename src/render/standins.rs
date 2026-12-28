//! Pure-matte storybook gouache architectural stand-in meshes for the 21 Milestone 1 custom Tripo
//! slots (`BB01–BB04`, `RB01–RB04`, `RE01–RE12`, `PR01`) plus the stride-locked walkable test hero.
//!
//! Each stand-in is drawn with the exact same pure-matte gouache shader as the 31 imported
//! `Sid9017/element` Tripo GLBs, and is automatically replaced the moment a finalized Tripo
//! `<stem>.glb` + `<stem>_rgba.png` file is dropped into `assets/scene/props/`.

use crate::render::glb::{RawMesh, upload_raw_mesh};
use raylib_sys as r;
use riftwatch::world_spec::AssetKind;

pub struct StandinModel {
    pub body: r::Model,
    pub emissive: Option<r::Model>,
    pub spinner: Option<r::Model>,
    pub spinner_offset: [f32; 3],
    pub mat_class: i32,
}

impl StandinModel {
    pub fn unload(self) {
        unsafe {
            r::UnloadModel(self.body);
            if let Some(m) = self.emissive {
                r::UnloadModel(m);
            }
            if let Some(m) = self.spinner {
                r::UnloadModel(m);
            }
        }
    }
}

struct MeshBuilder {
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    col: Vec<[u8; 4]>,
    idx: Vec<u16>,
}

impl MeshBuilder {
    fn new() -> Self {
        Self {
            pos: Vec::new(),
            norm: Vec::new(),
            uv: Vec::new(),
            col: Vec::new(),
            idx: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.pos.is_empty()
    }

    fn add_quad(&mut self, p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], rgb: [u8; 3]) {
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = u[1] * v[2] - u[2] * v[1];
        let ny = u[2] * v[0] - u[0] * v[2];
        let nz = u[0] * v[1] - u[1] * v[0];
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
        let n = [nx / len, ny / len, nz / len];
        let base = self.pos.len() as u16;
        let c = [rgb[0], rgb[1], rgb[2], 255];
        for (p, uv) in [(p0, [0.0, 0.0]), (p1, [1.0, 0.0]), (p2, [1.0, 1.0]), (p3, [0.0, 1.0])] {
            self.pos.push(p);
            self.norm.push(n);
            self.uv.push(uv);
            self.col.push(c);
        }
        self.idx
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn add_box(&mut self, center: [f32; 3], size: [f32; 3], rgb: [u8; 3]) {
        let [cx, cy, cz] = center;
        let hx = size[0] * 0.5;
        let hy = size[1] * 0.5;
        let hz = size[2] * 0.5;
        let v = [
            [cx - hx, cy - hy, cz + hz],
            [cx + hx, cy - hy, cz + hz],
            [cx + hx, cy + hy, cz + hz],
            [cx - hx, cy + hy, cz + hz],
            [cx - hx, cy - hy, cz - hz],
            [cx + hx, cy - hy, cz - hz],
            [cx + hx, cy + hy, cz - hz],
            [cx - hx, cy + hy, cz - hz],
        ];
        self.add_quad(v[0], v[1], v[2], v[3], rgb); // +Z
        self.add_quad(v[5], v[4], v[7], v[6], rgb); // -Z
        self.add_quad(v[4], v[0], v[3], v[7], rgb); // -X
        self.add_quad(v[1], v[5], v[6], v[2], rgb); // +X
        self.add_quad(v[3], v[2], v[6], v[7], rgb); // +Y
        self.add_quad(v[4], v[5], v[1], v[0], rgb); // -Y
    }

    #[allow(clippy::too_many_arguments)]
    fn add_prism(
        &mut self,
        center_xz: [f32; 2],
        y0: f32,
        y1: f32,
        r0: f32,
        r1: f32,
        sides: usize,
        rgb: [u8; 3],
    ) {
        let [cx, cz] = center_xz;
        for i in 0..sides {
            let a0 = (i as f32 / sides as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32 / sides as f32) * std::f32::consts::TAU;
            let p0 = [cx + a0.cos() * r0, y0, cz + a0.sin() * r0];
            let p1 = [cx + a1.cos() * r0, y0, cz + a1.sin() * r0];
            let p2 = [cx + a1.cos() * r1, y1, cz + a1.sin() * r1];
            let p3 = [cx + a0.cos() * r1, y1, cz + a0.sin() * r1];
            // Outward CCW winding around +Y (sin/cos increases clockwise from +X toward +Z)
            self.add_quad(p1, p0, p3, p2, rgb);

            // Top cap triangle fan (CCW viewed from +Y)
            if r1 > 0.01 {
                let top_c = [cx, y1, cz];
                let base = self.pos.len() as u16;
                let c = [rgb[0], rgb[1], rgb[2], 255];
                for p in [top_c, p2, p3] {
                    self.pos.push(p);
                    self.norm.push([0.0, 1.0, 0.0]);
                    self.uv.push([0.5, 0.5]);
                    self.col.push(c);
                }
                self.idx.extend_from_slice(&[base, base + 1, base + 2]);
            }
        }
    }

    fn add_crystal(&mut self, center: [f32; 3], r: f32, h: f32, rgb: [u8; 3]) {
        let [cx, cy, cz] = center;
        let sides = 6;
        let top = [cx, cy + h * 0.5, cz];
        let bot = [cx, cy - h * 0.5, cz];
        for i in 0..sides {
            let a0 = (i as f32 / sides as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32 / sides as f32) * std::f32::consts::TAU;
            let p0 = [cx + a0.cos() * r, cy, cz + a0.sin() * r];
            let p1 = [cx + a1.cos() * r, cy, cz + a1.sin() * r];
            self.add_tri(p1, p0, top, rgb);
            self.add_tri(p0, p1, bot, rgb);
        }
    }

    fn add_tri(&mut self, p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], rgb: [u8; 3]) {
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = u[1] * v[2] - u[2] * v[1];
        let ny = u[2] * v[0] - u[0] * v[2];
        let nz = u[0] * v[1] - u[1] * v[0];
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
        let n = [nx / len, ny / len, nz / len];
        let base = self.pos.len() as u16;
        let c = [rgb[0], rgb[1], rgb[2], 255];
        for p in [p0, p1, p2] {
            self.pos.push(p);
            self.norm.push(n);
            self.uv.push([0.5, 0.5]);
            self.col.push(c);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }

    fn build(self, shader: r::Shader) -> r::Model {
        let raw = RawMesh {
            positions: self.pos,
            normals: self.norm,
            uvs: self.uv,
            indices: self.idx,
        };
        let mesh = upload_raw_mesh(&raw, Some(&self.col));
        unsafe {
            let m = r::LoadModelFromMesh(mesh);
            (*m.materials).shader = shader;
            m
        }
    }
}

pub fn build_standin(kind: AssetKind, shader: r::Shader) -> StandinModel {
    let mut b = MeshBuilder::new();
    let mut e = MeshBuilder::new();
    let mut s = MeshBuilder::new();
    let mut spin_off = [0.0, 0.0, 0.0];

    let stone = [146, 154, 148];
    let stone_dark = [104, 114, 110];
    let moss = [92, 146, 62];
    let cyan_glow = [74, 218, 228];

    let brick = [168, 72, 52];
    let brick_dark = [132, 54, 42];
    let iron = [68, 74, 80];
    let timber = [126, 86, 52];
    let forge_glow = [246, 118, 48];
    let amber_glow = [248, 178, 68];

    match kind {
        AssetKind::Bb01BlueTower => {
            // Tiered dry-stone obelisk + moss cap + floating spinning cyan crystal (6.2m)
            b.add_prism([0.0, 0.0], 0.0, 0.8, 1.85, 1.55, 8, stone_dark);
            b.add_prism([0.0, 0.0], 0.8, 4.1, 1.25, 0.78, 6, stone);
            b.add_prism([0.0, 0.0], 4.1, 4.5, 1.15, 1.05, 6, moss);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2;
                b.add_box([a.cos() * 1.15, 1.8, a.sin() * 1.15], [0.45, 2.6, 0.45], stone_dark);
            }
            s.add_crystal([0.0, 0.0, 0.0], 0.68, 1.9, cyan_glow);
            spin_off = [0.0, 5.45, 0.0];
        }
        AssetKind::Bb02BlueNexus => {
            // Grand circular mossy stone dais + 4 leaning monolith pillars + giant cyan heart crystal (7.8m)
            b.add_prism([0.0, 0.0], 0.0, 0.65, 3.2, 2.8, 10, stone_dark);
            b.add_prism([0.0, 0.0], 0.65, 1.35, 2.4, 2.0, 10, stone);
            b.add_prism([0.0, 0.0], 1.35, 1.55, 2.05, 1.95, 10, moss);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                b.add_prism([a.cos() * 2.15, a.sin() * 2.15], 0.6, 4.6, 0.55, 0.34, 5, stone);
            }
            s.add_crystal([0.0, 0.0, 0.0], 1.35, 3.9, cyan_glow);
            spin_off = [0.0, 4.6, 0.0];
        }
        AssetKind::Bb03BlueFountain => {
            // Grand stone waterfall altar arch
            b.add_prism([0.0, 0.0], 0.0, 0.55, 3.8, 3.5, 8, stone_dark);
            b.add_box([-2.4, 2.6, -1.1], [1.4, 4.8, 1.6], stone);
            b.add_box([2.4, 2.6, -1.1], [1.4, 4.8, 1.6], stone);
            b.add_box([0.0, 5.0, -1.1], [6.6, 1.1, 1.9], stone);
            b.add_box([0.0, 5.65, -1.1], [6.2, 0.35, 1.7], moss);
            e.add_crystal([0.0, 3.2, -0.6], 0.55, 1.5, cyan_glow);
        }
        AssetKind::Bb04BlueHighgroundGate => {
            b.add_box([-3.6, 1.9, 0.0], [1.3, 3.8, 1.4], stone);
            b.add_box([3.6, 1.9, 0.0], [1.3, 3.8, 1.4], stone);
            b.add_box([-3.6, 3.9, 0.0], [1.45, 0.3, 1.5], moss);
            b.add_box([3.6, 3.9, 0.0], [1.45, 0.3, 1.5], moss);
            e.add_crystal([-3.6, 2.7, 0.72], 0.24, 0.65, cyan_glow);
            e.add_crystal([3.6, 2.7, 0.72], 0.24, 0.65, cyan_glow);
        }
        AssetKind::Rb01RedTower => {
            // Red terracotta brick steam-cannon tower + oxidized cast-iron bands + spinning gear & ember core
            b.add_prism([0.0, 0.0], 0.0, 0.9, 1.9, 1.65, 8, iron);
            b.add_prism([0.0, 0.0], 0.9, 4.3, 1.35, 1.05, 8, brick);
            b.add_prism([0.0, 0.0], 2.5, 2.85, 1.42, 1.42, 8, iron);
            b.add_prism([0.0, 0.0], 4.3, 4.8, 1.45, 1.25, 8, iron);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2;
                b.add_box([a.cos() * 1.15, 2.5, a.sin() * 1.15], [0.36, 3.8, 0.36], iron);
            }
            // Side wooden gear & ember core
            b.add_box([1.35, 3.0, 0.0], [0.35, 1.6, 1.6], timber);
            s.add_crystal([0.0, 0.0, 0.0], 0.72, 1.75, forge_glow);
            spin_off = [0.0, 5.45, 0.0];
        }
        AssetKind::Rb02RedNexus => {
            // Terracotta & cast-iron octagonal forge core + 4 piston arms + spinning molten core (7.8m)
            b.add_prism([0.0, 0.0], 0.0, 0.75, 3.3, 2.9, 8, iron);
            b.add_prism([0.0, 0.0], 0.75, 1.65, 2.6, 2.3, 8, brick);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
                b.add_box([a.cos() * 2.1, 2.9, a.sin() * 2.1], [0.85, 4.4, 0.85], iron);
                b.add_box([a.cos() * 1.9, 4.8, a.sin() * 1.9], [1.1, 0.6, 1.1], brick_dark);
                b.add_box([a.cos() * 2.35, 2.2, a.sin() * 2.35], [0.55, 1.5, 0.55], timber);
            }
            s.add_crystal([0.0, 0.0, 0.0], 1.4, 3.7, forge_glow);
            spin_off = [0.0, 4.5, 0.0];
        }
        AssetKind::Rb03RedForgeFountain => {
            b.add_prism([0.0, 0.0], 0.0, 0.6, 3.8, 3.5, 8, iron);
            b.add_box([-2.5, 2.6, -1.1], [1.5, 4.9, 1.7], brick);
            b.add_box([2.5, 2.6, -1.1], [1.5, 4.9, 1.7], brick);
            b.add_box([0.0, 5.1, -1.1], [6.8, 1.2, 2.0], iron);
            b.add_box([-2.5, 5.9, -1.1], [0.9, 1.4, 0.9], brick_dark);
            b.add_box([2.5, 5.9, -1.1], [0.9, 1.4, 0.9], brick_dark);
            e.add_box([0.0, 2.2, -1.2], [3.1, 2.6, 0.6], forge_glow);
        }
        AssetKind::Rb04RedHighgroundGate => {
            b.add_box([-3.6, 1.9, 0.0], [1.4, 3.8, 1.4], brick);
            b.add_box([3.6, 1.9, 0.0], [1.4, 3.8, 1.4], brick);
            b.add_box([-3.6, 3.7, 0.0], [1.6, 0.5, 1.6], iron);
            b.add_box([3.6, 3.7, 0.0], [1.6, 0.5, 1.6], iron);
            e.add_box([-3.6, 2.6, 0.72], [0.42, 0.75, 0.2], amber_glow);
            e.add_box([3.6, 2.6, 0.72], [0.42, 0.75, 0.2], amber_glow);
        }
        AssetKind::Re01RedBrickWall => {
            b.add_box([0.0, 0.65, 0.0], [4.3, 1.3, 0.95], brick);
            b.add_box([0.0, 1.35, 0.0], [4.45, 0.22, 1.1], iron);
            b.add_box([-1.6, 0.65, 0.0], [0.35, 1.35, 1.12], iron);
            b.add_box([1.6, 0.65, 0.0], [0.35, 1.35, 1.12], iron);
        }
        AssetKind::Re02RedIronStair => {
            for step in 0..6 {
                let f = step as f32 / 6.0;
                let h = (step as f32 + 1.0) * 0.28;
                b.add_box([0.0, h * 0.5, -1.1 + f * 2.2], [4.5, h, 0.44], brick);
            }
            b.add_box([-2.3, 0.95, 0.0], [0.35, 1.9, 2.6], iron);
            b.add_box([2.3, 0.95, 0.0], [0.35, 1.9, 2.6], iron);
        }
        AssetKind::Re03RedTrussBridge => {
            b.add_box([0.0, 0.35, 0.0], [3.4, 0.35, 10.8], timber);
            b.add_box([-1.65, 1.0, 0.0], [0.22, 1.1, 10.8], iron);
            b.add_box([1.65, 1.0, 0.0], [0.22, 1.1, 10.8], iron);
            for z in [-4.5, -1.5, 1.5, 4.5] {
                b.add_box([-1.65, 0.9, z], [0.32, 1.5, 0.32], brick_dark);
                b.add_box([1.65, 0.9, z], [0.32, 1.5, 0.32], brick_dark);
            }
        }
        AssetKind::Re04RedChimney => {
            b.add_prism([0.0, 0.0], 0.0, 1.6, 1.5, 1.25, 8, iron);
            b.add_prism([0.0, 0.0], 1.6, 7.6, 1.15, 0.72, 8, brick);
            b.add_prism([0.0, 0.0], 4.4, 4.75, 1.05, 1.05, 8, iron);
            b.add_prism([0.0, 0.0], 7.5, 8.2, 0.88, 0.92, 8, iron);
            e.add_prism([0.0, 0.0], 8.15, 8.45, 0.62, 0.58, 6, forge_glow);
        }
        AssetKind::Re05RedSlagCliff => {
            b.add_prism([0.0, 0.0], 0.0, 2.65, 1.95, 1.55, 7, [76, 62, 58]);
            b.add_prism([0.85, 0.5], 0.0, 1.85, 1.15, 0.85, 6, brick_dark);
            b.add_prism([-0.8, -0.55], 0.0, 2.15, 1.1, 0.9, 6, iron);
        }
        AssetKind::Re06RedPipeArch => {
            b.add_prism([-1.7, 0.0], 0.0, 2.8, 0.45, 0.42, 8, brick);
            b.add_prism([1.7, 0.0], 0.0, 2.8, 0.45, 0.42, 8, brick);
            b.add_box([0.0, 2.85, 0.0], [4.0, 0.65, 0.72], iron);
            b.add_box([0.0, 3.25, 0.0], [2.4, 0.35, 0.45], timber);
        }
        AssetKind::Re07RedSlagBoulder => {
            b.add_prism([0.0, 0.0], 0.0, 1.05, 0.95, 0.58, 7, [84, 62, 56]);
            b.add_prism([0.55, 0.3], 0.0, 0.65, 0.55, 0.32, 6, brick_dark);
        }
        AssetKind::Re08RedGearScrap => {
            b.add_prism([0.0, 0.0], 0.0, 0.42, 1.05, 1.0, 10, timber);
            b.add_prism([0.55, -0.35], 0.0, 0.95, 0.58, 0.52, 8, iron);
            b.add_box([-0.55, 0.4, 0.4], [0.85, 0.75, 0.75], brick);
        }
        AssetKind::Re09RedLampPost => {
            b.add_prism([0.0, 0.0], 0.0, 0.45, 0.45, 0.35, 6, brick);
            b.add_prism([0.0, 0.0], 0.45, 1.75, 0.16, 0.13, 6, iron);
            b.add_box([0.0, 1.85, 0.0], [0.46, 0.46, 0.46], iron);
            e.add_box([0.0, 1.85, 0.0], [0.34, 0.34, 0.34], amber_glow);
        }
        AssetKind::Re10RedCharredTree => {
            // Smoked ironwood trunk + muted russet-ochre storybook canopy
            b.add_prism([0.0, 0.0], 0.0, 2.8, 0.68, 0.36, 7, [76, 56, 48]);
            b.add_prism([0.0, 0.0], 2.4, 4.4, 1.85, 1.05, 7, [156, 92, 48]);
            b.add_prism([1.1, 0.6], 2.0, 3.6, 1.25, 0.65, 7, [138, 74, 42]);
            b.add_prism([-0.9, -0.7], 2.2, 3.8, 1.35, 0.72, 7, [168, 108, 52]);
        }
        AssetKind::Re11RedDryReeds => {
            for i in 0..7 {
                let a = i as f32 * std::f32::consts::TAU / 7.0;
                let r = if i == 0 { 0.0 } else { 0.65 };
                b.add_prism(
                    [a.cos() * r, a.sin() * r],
                    0.0,
                    1.65 + (i % 3) as f32 * 0.22,
                    0.18,
                    0.05,
                    5,
                    [164, 112, 54],
                );
            }
        }
        AssetKind::Re12RedSteamVent => {
            b.add_box([0.0, 0.08, 0.0], [1.6, 0.16, 1.6], iron);
            e.add_box([0.0, 0.17, 0.0], [1.1, 0.04, 1.1], [220, 140, 86]);
        }
        AssetKind::Pr01RedSteamValve => {
            // Red Healing Well (symmetrical counterpart to Blue reused 08_dew_stone_basin)
            b.add_prism([0.0, 0.0], 0.0, 0.45, 0.92, 0.82, 8, brick);
            b.add_prism([0.0, 0.0], 0.45, 1.15, 0.46, 0.42, 8, iron);
            s.add_prism([0.0, 0.0], -0.06, 0.06, 0.62, 0.62, 8, amber_glow);
            spin_off = [0.0, 1.22, 0.0];
        }
        _ => {
            b.add_box([0.0, 0.5, 0.0], [1.0, 1.0, 1.0], stone);
        }
    }

    StandinModel {
        body: b.build(shader),
        emissive: (!e.is_empty()).then(|| e.build(shader)),
        spinner: (!s.is_empty()).then(|| s.build(shader)),
        spinner_offset: spin_off,
        mat_class: kind.mat_class(),
    }
}

/// Build a simple stylized adult-proportioned (6.8 head) matte hero stand-in for Milestone 1
/// stride-lock & tall-grass stealth verification (until Milestone 2 Tripo hero models arrive).
pub fn build_hero_standin(shader: r::Shader) -> r::Model {
    let mut b = MeshBuilder::new();
    // Normalized height ~1.0m, scaled by `hero.height_m` at draw time
    // Boots & legs
    b.add_box([-0.10, 0.22, 0.0], [0.11, 0.44, 0.13], [46, 48, 56]);
    b.add_box([0.10, 0.22, 0.0], [0.11, 0.44, 0.13], [46, 48, 56]);
    // Torso & cloak
    b.add_prism([0.0, 0.0], 0.42, 0.78, 0.20, 0.24, 6, [225, 225, 225]);
    b.add_box([0.0, 0.62, -0.14], [0.36, 0.44, 0.08], [185, 185, 195]);
    // Shoulders
    b.add_box([-0.24, 0.72, 0.0], [0.14, 0.14, 0.16], [240, 240, 240]);
    b.add_box([0.24, 0.72, 0.0], [0.14, 0.14, 0.16], [240, 240, 240]);
    // Head & hood
    b.add_prism([0.0, 0.0], 0.80, 0.99, 0.13, 0.10, 7, [235, 235, 235]);
    // Twin forward blades/weapon silhouette
    b.add_box([0.28, 0.52, 0.22], [0.06, 0.08, 0.44], [140, 235, 242]);
    b.add_box([-0.28, 0.52, 0.22], [0.06, 0.08, 0.44], [140, 235, 242]);
    b.build(shader)
}
