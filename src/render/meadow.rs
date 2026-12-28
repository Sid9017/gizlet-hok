//! Port of `Sid9017/element`'s instanced velvet meadow renderer (`meadow.rs` + `meadow.vert`):
//! - A single `4m x 4m` dense turf square (`~306 blades/m²` on Desktop, `~104 blades/m²` on R36S)
//!   with 3-segment curved tapered blades, 5-petal wildflowers, silvergrass/reed plumes inside
//!   the 22 MOBA stealth bushes, and subtle trail-rim pebbles.
//! - Baked on GPU at startup:
//!   - `uPlots` (`512x512`, 48m repeat): organic clump tone, tallness, ragged border, wildflowers
//!   - `uCarpet` (`1024x1024`, 8m repeat): painted blade-stroke ground texture matching the exact 3D blades
//!   - `uWorldMap` (`512x512` `RGBA16F` half-float): terrain height, grass/bush height, lane wear, biome
//! - Drawn via GPU instancing (`rlDrawVertexArrayElementsInstanced`) across visible `4m x 4m` cells
//!   around the camera focus, with real directional shadow lookup & radial hero-foot parting!

use crate::render::shaders::{MEADOW_SHARED_GLSL, compile_shader};
use raylib_sys as r;
use riftwatch::world_spec::{
    PLAYABLE_HALF, SCENIC_HALF, biome_industry, bush_weight_at, road_wear_at, terrain_normal,
    terrain_y, vnoise,
};
use std::f32::consts::TAU;
use std::ffi::CStr;

/// Side of one instanced square of turf in metres (identical to `element`).
const CELL: f32 = 4.0;
/// Blades drawn within this radius around camera focus; beyond, `uCarpet` + `uPlots` takes over seamlessly.
#[cfg(feature = "gizlet-os")]
const VIEW: f32 = 22.0;
#[cfg(not(feature = "gizlet-os"))]
const VIEW: f32 = 34.0;

/// MobaPlay camera looks from `+Z` toward `-Z`: camera side is `(0, 1)`, screen right is `(1, 0)`.
const CAMERA_SIDE: (f32, f32) = (0.0, 1.0);
const RIGHT: (f32, f32) = (1.0, 0.0);

const LENGTH_UNIT: f32 = 1.5;
const SPREAD: f32 = 0.06;
const SPREAD_LITE: f32 = 0.14;
const CARPET_SPAN: f32 = 8.0;
const WORLD_MAP_SIDE: i32 = 512;

/// Deterministic fast PRNG matching `element/src/bin/hero3d/scene.rs`.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// Packed 20-byte vertex matching `element/src/bin/hero3d/meadow.rs` (`u16` index safe!).
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    /// Root in the `4m x 4m` square `[0..1]`, chance `[0..1]`, length (`LENGTH_UNIT`).
    root: [u16; 4],
    /// Blades: `[along, signed_half_w, across_x, across_z]`.
    /// Flowers: `[1, offset_x/16, offset_y/16, offset_z/16]`.
    /// Trail pebbles: `[0, offset_x/4, offset_y/4, offset_z/4]`.
    edge: [i8; 4],
    /// `[lean_x*0.5+0.5, lean_z*0.5+0.5, width, lightness]`.
    habit: [u8; 4],
    /// `[r, g, b, kind]`: `0` blade, `64` pebble/litter, `127` flower, `255` bush plume.
    paint: [u8; 4],
}

struct Sowing {
    blades: f32,
    row: usize,
    width: f32,
    joints: &'static [(f32, f32)],
    flowers: f32,
    plumes: f32,
    pebbles: f32,
    fine: bool,
}

const FULL: Sowing = Sowing {
    blades: 306.0,
    row: 1,
    width: 0.48,
    joints: &[(0.0, 0.54), (0.36, 1.0), (0.72, 0.68)],
    flowers: 8.5,
    plumes: 3.4,
    pebbles: 12.0,
    fine: true,
};

#[cfg(feature = "gizlet-os")]
const LITE: Sowing = Sowing {
    blades: 104.0,
    row: 4,
    width: 0.94,
    joints: &[],
    flowers: 7.0,
    plumes: 2.2,
    pebbles: 8.0,
    fine: false,
};

struct Turf {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    /// Index endpoints for `[grass+flowers, bush_plumes, trail_pebbles]`.
    ends: [usize; 3],
}

fn unsigned(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn signed(v: f32) -> i8 {
    (v.clamp(-1.0, 1.0) * 127.0).round() as i8
}

fn sun_dir() -> [f32; 3] {
    let raw = [-0.56053_f32, 0.74070, -0.37035];
    let l = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
    [raw[0] / l, raw[1] / l, raw[2] / l]
}

impl Turf {
    fn grow(from: &Sowing) -> Self {
        let mut rng = Rng(0x6b79_31d5);
        let mut turf = Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            ends: [0; 3],
        };
        let side = (CELL * (from.blades / from.row as f32).sqrt()).round() as usize;
        let mut roots: Vec<(f32, f32)> = (0..side * side)
            .map(|k| {
                let (x, z) = ((k % side) as f32 + rng.next(), (k / side) as f32 + rng.next());
                (x / side as f32 * CELL, z / side as f32 * CELL)
            })
            .collect();
        // Front-to-back relative to MOBA camera (+Z first) for early-Z speed
        roots.sort_by(|a, b| {
            (b.0 * CAMERA_SIDE.0 + b.1 * CAMERA_SIDE.1)
                .total_cmp(&(a.0 * CAMERA_SIDE.0 + a.1 * CAMERA_SIDE.1))
        });

        for (x, z) in roots {
            const TUFT: f32 = 0.25;
            let out = |v: f32| (v / TUFT).fract() - 0.5;
            let fan = out(x) * RIGHT.0 + out(z) * RIGHT.1;
            let length = if rng.next() < 0.10 {
                rng.range(1.12, 1.34)
            } else {
                rng.range(0.72, 1.08)
            };
            let sideways = fan * 0.60 + rng.range(-0.26, 0.26);
            if from.row > 1 {
                turf.row(&mut rng, (x, z), length, sideways, from.width, from.row);
            } else {
                turf.blade(
                    &mut rng,
                    (x, z),
                    length,
                    (sideways, 0.0),
                    from.width,
                    from.joints,
                    [0; 4],
                );
            }
        }
        let count = |per_m2: f32| 0..(per_m2 * CELL * CELL) as usize;
        for _ in count(from.flowers) {
            turf.flower(&mut rng, from.fine);
        }
        turf.ends[0] = turf.indices.len();

        for _ in count(from.plumes) {
            turf.plume(&mut rng, from.fine);
        }
        turf.ends[1] = turf.indices.len();

        for _ in count(from.pebbles) {
            let size = 0.020 + 0.048 * rng.next().powf(2.2);
            turf.pebble(&mut rng, size, from.fine);
        }
        turf.ends[2] = turf.indices.len();

        assert!(
            turf.vertices.len() <= u16::MAX as usize + 1,
            "turf too dense ({}) for 16-bit indices",
            turf.vertices.len()
        );
        turf
    }

    fn root(&self, rng: &mut Rng, (x, z): (f32, f32), length: f32) -> [u16; 4] {
        [x / CELL, z / CELL, rng.next(), length / LENGTH_UNIT]
            .map(|v| (v.clamp(0.0, 1.0) * 65535.0) as u16)
    }

    #[allow(clippy::too_many_arguments)]
    fn blade(
        &mut self,
        rng: &mut Rng,
        at: (f32, f32),
        length: f32,
        lean: (f32, f32),
        width: f32,
        joints: &[(f32, f32)],
        paint: [u8; 4],
    ) {
        let depthways = lean.1 + rng.range(-0.22, 0.24);
        let lean_v = [
            RIGHT.0 * lean.0 + CAMERA_SIDE.0 * depthways,
            RIGHT.1 * lean.0 + CAMERA_SIDE.1 * depthways,
        ];
        let (s, c) = rng.range(-0.75, 0.75).sin_cos();
        let across = [RIGHT.0 * c - RIGHT.1 * s, RIGHT.1 * c + RIGHT.0 * s];
        let habit = [
            lean_v[0] * 0.5 + 0.5,
            lean_v[1] * 0.5 + 0.5,
            width * rng.range(0.78, 1.16),
            rng.next(),
        ]
        .map(unsigned);
        let root = self.root(rng, at, length);
        let first = self.vertices.len() as u16;
        let ends = joints
            .iter()
            .flat_map(|&(t, w)| [(t, -w), (t, w)])
            .chain([(1.0, 0.0)]);
        for (t, half) in ends {
            let edge = [t, half, across[0], across[1]].map(signed);
            self.vertices.push(Vertex {
                root,
                edge,
                habit,
                paint,
            });
        }
        for k in 0..joints.len() as u16 {
            let a = first + k * 2;
            self.indices.extend([a, a + 1, a + 2]);
            if k + 1 < joints.len() as u16 {
                self.indices.extend([a + 2, a + 1, a + 3]);
            }
        }
    }

    fn row(
        &mut self,
        rng: &mut Rng,
        at: (f32, f32),
        length: f32,
        sideways: f32,
        width: f32,
        count: usize,
    ) {
        let (s, c) = rng.range(-0.55, 0.55).sin_cos();
        let across = [RIGHT.0 * c - RIGHT.1 * s, RIGHT.1 * c + RIGHT.0 * s];
        let root = self.root(rng, at, length);
        let light = unsigned(rng.next());
        let first = self.vertices.len() as u16;
        let place = |k: f32| k / count as f32 * 2.0 - 1.0;
        for k in 0..=count {
            let edge = [0.0, place(k as f32), across[0], across[1]].map(signed);
            self.vertices.push(Vertex {
                root,
                edge,
                habit: [127, 127, unsigned(width), light],
                paint: [0; 4],
            });
        }
        for k in 0..count {
            let middle = place(k as f32 + rng.range(0.30, 0.70));
            let (side, deep) = (
                sideways + middle * 0.16 + rng.range(-0.20, 0.20),
                rng.range(-0.22, 0.24),
            );
            let lean_v = [
                RIGHT.0 * side + CAMERA_SIDE.0 * deep,
                RIGHT.1 * side + CAMERA_SIDE.1 * deep,
            ];
            let edge = [rng.range(0.66, 1.0), middle, across[0], across[1]].map(signed);
            let habit = [
                unsigned(lean_v[0] * 0.5 + 0.5),
                unsigned(lean_v[1] * 0.5 + 0.5),
                unsigned(width),
                light,
            ];
            self.vertices.push(Vertex {
                root,
                edge,
                habit,
                paint: [0; 4],
            });
            let foot = first + k as u16;
            self.indices
                .extend([foot, foot + 1, first + (count + 1 + k) as u16]);
        }
    }

    fn flower(&mut self, rng: &mut Rng, fine: bool) {
        let at = (rng.next() * CELL, rng.next() * CELL);
        let length = rng.range(0.86, 1.10);
        let root = self.root(rng, at, length);
        let petal = match rng.next() {
            p if p < 0.52 => [226, 224, 202],
            p if p < 0.76 => [222, 202, 114],
            _ => [174, 184, 212],
        };
        let habit = [0.5, 0.5, 0.0, rng.next()].map(unsigned);
        let (size, turn) = (rng.range(0.020, 0.036), rng.next() * TAU);
        let mut corner = |a: f32, rad: f32, tint: [u8; 3]| {
            let (s, c) = a.sin_cos();
            let (u, v) = (c * rad * 16.0, s * rad * 16.0);
            let offset = [
                RIGHT.0 * u - CAMERA_SIDE.0 * v * 0.55,
                v * 0.62,
                RIGHT.1 * u - CAMERA_SIDE.1 * v * 0.55,
            ];
            let edge = [1.0, offset[0], offset[1], offset[2]].map(signed);
            self.vertices.push(Vertex {
                root,
                edge,
                habit,
                paint: [tint[0], tint[1], tint[2], 127],
            });
            self.vertices.len() as u16 - 1
        };
        if !fine {
            let corners = [0.0, 1.0, 2.0].map(|k| corner(turn + k * TAU / 3.0, size * 1.25, petal));
            self.indices.extend(corners);
            return;
        }
        let heart = corner(0.0, 0.0, [228, 208, 128]);
        for k in 0..5 {
            let a = turn + k as f32 * TAU / 5.0;
            let (left, tip, right) = (
                corner(a - 0.56, size * 0.82, petal),
                corner(a, size, petal),
                corner(a + 0.56, size * 0.82, petal),
            );
            self.indices.extend([heart, left, tip, heart, tip, right]);
        }
    }

    fn litter(&mut self, root: [u16; 4], [x, y, z]: [f32; 3], tone: [f32; 3], light: f32) -> u16 {
        let edge = [0.0, x * 4.0, y * 4.0, z * 4.0].map(signed);
        let [rc, g, b] = tone.map(|c| (c * light * 255.0).clamp(0.0, 255.0) as u8);
        self.vertices.push(Vertex {
            root,
            edge,
            habit: [127; 4],
            paint: [rc, g, b, 64],
        });
        self.vertices.len() as u16 - 1
    }

    fn pebble(&mut self, rng: &mut Rng, size: f32, fine: bool) {
        let at = (rng.next() * CELL, rng.next() * CELL);
        let root = self.root(rng, at, 0.0);
        let tone = match rng.next() {
            p if p < 0.55 => [0.84, 0.75, 0.58],
            p if p < 0.80 => [0.78, 0.66, 0.55],
            _ => [0.68, 0.66, 0.58],
        };
        let tone = tone.map(|c| c * rng.range(0.92, 1.06));
        let tall = size * rng.range(0.55, 0.80);
        let sides = 5usize;
        let turn = rng.next() * TAU;
        let rim: Vec<(f32, f32)> = (0..sides)
            .map(|k| {
                let (s, c) =
                    (turn + (k as f32 + rng.range(-0.22, 0.22)) * TAU / sides as f32).sin_cos();
                let rad = size * rng.range(0.84, 1.12);
                (c * rad, s * rad * 0.86)
            })
            .collect();
        let sun = sun_dir();
        let light =
            |x: f32, y: f32, z: f32| 0.66 + 0.40 * (x * sun[0] + y * sun[1] + z * sun[2]).max(0.0);
        let fan = |heart: u16, ring: &[u16]| -> Vec<u16> {
            (0..sides)
                .flat_map(|k| [heart, ring[(k + 1) % sides], ring[k]])
                .collect()
        };
        let top = self.litter(root, [0.0, tall, 0.0], tone, light(0.0, 1.0, 0.0));
        let ring: Vec<u16> = rim
            .iter()
            .map(|&(x, z)| {
                let l = light(x / size * 0.8, 0.6, z / size * 0.8) * if fine { 0.82 } else { 0.72 };
                self.litter(root, [x, tall * 0.12, z], tone, l)
            })
            .collect();
        self.indices.extend(fan(top, &ring));
    }

    fn plume(&mut self, rng: &mut Rng, fine: bool) {
        let at = (rng.next() * CELL, rng.next() * CELL);
        let lean = (rng.range(-0.34, 0.34), rng.range(-0.12, 0.12));
        let length = rng.range(1.05, 1.32);
        let straw = [204, 212, 166, 255];
        let silk = [228, 224, 188, 255];
        let slim = if fine {
            0.44
        } else {
            0.44 * SPREAD / SPREAD_LITE
        };
        self.blade(
            rng,
            at,
            length * 0.96,
            lean,
            slim,
            &[(0.0, 0.55), (0.50, 0.45)],
            straw,
        );
        let broad = unsigned(if fine { 1.0 } else { SPREAD / SPREAD_LITE });
        let stem = self.vertices[self.vertices.len() - 1];
        let mut feather = |from: f32, to: f32, half: f32, side: f32| {
            let first = self.vertices.len() as u16;
            for (t, w) in [
                (from, side * 0.35),
                (from + (to - from) * 0.45, side * 0.35 + half),
                (from + (to - from) * 0.40, side * 0.35 - half),
                (to, side),
            ] {
                let edge = [signed(t), signed(w), stem.edge[2], stem.edge[3]];
                self.vertices.push(Vertex {
                    edge,
                    habit: [stem.habit[0], stem.habit[1], broad, stem.habit[3]],
                    paint: silk,
                    ..stem
                });
            }
            self.indices
                .extend([first, first + 1, first + 2, first + 2, first + 1, first + 3]);
        };
        feather(0.54, 1.0, 0.38, 0.0);
        for &(from, to, side) in &[(0.55, 0.78, 0.68), (0.60, 0.84, -0.70)] {
            feather(from, to, 0.18, side);
        }
    }
}

struct Sheet {
    vao: u32,
    buffers: [u32; 2],
    ends: [usize; 3],
}

impl Sheet {
    fn upload(turf: &Turf) -> Self {
        const SHORTS: i32 = 0x1403; // GL_UNSIGNED_SHORT
        const BYTES: i32 = 0x1400; // GL_BYTE
        const UBYTES: i32 = r::RL_UNSIGNED_BYTE as i32;
        unsafe {
            let vao = r::rlLoadVertexArray();
            r::rlEnableVertexArray(vao);
            let vertices = r::rlLoadVertexBuffer(
                turf.vertices.as_ptr().cast(),
                std::mem::size_of_val(&turf.vertices[..]) as i32,
                false,
            );
            for (slot, (kind, offset)) in
                [(SHORTS, 0), (BYTES, 8), (UBYTES, 12), (UBYTES, 16)]
                    .into_iter()
                    .enumerate()
            {
                r::rlSetVertexAttribute(
                    slot as u32,
                    4,
                    kind,
                    true,
                    std::mem::size_of::<Vertex>() as i32,
                    offset,
                );
                r::rlEnableVertexAttribute(slot as u32);
            }
            let indices = r::rlLoadVertexBufferElement(
                turf.indices.as_ptr().cast(),
                std::mem::size_of_val(&turf.indices[..]) as i32,
                false,
            );
            r::rlDisableVertexArray();
            Self {
                vao,
                buffers: [vertices, indices],
                ends: turf.ends,
            }
        }
    }

    fn draw(&self, part: usize, copies: usize) {
        let first = if part == 0 { 0 } else { self.ends[part - 1] };
        if copies == 0 || first == self.ends[part] {
            return;
        }
        unsafe {
            r::rlEnableVertexArray(self.vao);
            r::rlDrawVertexArrayElementsInstanced(
                first as i32,
                (self.ends[part] - first) as i32,
                std::ptr::null(),
                copies as i32,
            );
            r::rlDisableVertexArray();
        }
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            r::rlUnloadVertexArray(self.vao);
            for id in self.buffers {
                r::rlUnloadVertexBuffer(id);
            }
        }
    }
}

/// Deterministic cell UV shift so adjacent `4m x 4m` cells never repeat visibly.
fn cell_shift(cx: i32, cz: i32) -> [f32; 2] {
    let mut k = (cx as u32).wrapping_mul(374_761_393) ^ (cz as u32).wrapping_mul(668_265_263);
    k = (k ^ (k >> 13)).wrapping_mul(1_274_126_177);
    k ^= k >> 16;
    [(k & 0xffff) as f32 / 65536.0, (k >> 16) as f32 / 65536.0]
}

/// IEEE-754 half-float conversion matching `element/src/bin/hero3d/gpu.rs` (GLES 3.0 filterable!).
pub fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let size = v.abs().min(65504.0);
    if size < 6.1035e-5 {
        return sign | (size * 16_777_216.0).round() as u16;
    }
    let bits = size.to_bits() + 0x1000;
    sign | ((bits >> 13) - (112 << 10)) as u16
}

fn set_tex_params(tex_id: u32, min_filter: u32, wrap: u32) {
    unsafe {
        for (what, how) in [
            (r::RL_TEXTURE_MIN_FILTER, min_filter),
            (r::RL_TEXTURE_MAG_FILTER, r::RL_TEXTURE_FILTER_LINEAR),
            (r::RL_TEXTURE_WRAP_S, wrap),
            (r::RL_TEXTURE_WRAP_T, wrap),
        ] {
            r::rlTextureParameters(tex_id, what as i32, how as i32);
        }
    }
}

fn painted_square(side: i32, paint: impl FnOnce()) -> u32 {
    unsafe {
        let mut target = r::LoadRenderTexture(side, side);
        r::BeginTextureMode(target);
        r::ClearBackground(r::Color { r: 0, g: 110, b: 0, a: 255 });
        r::rlEnableDepthTest();
        r::rlDisableBackfaceCulling();
        r::rlDisableColorBlend();
        paint();
        r::rlEnableColorBlend();
        r::rlEnableBackfaceCulling();
        r::rlDisableDepthTest();
        r::EndTextureMode();
        r::GenTextureMipmaps(&mut target.texture);
        set_tex_params(
            target.texture.id,
            r::RL_TEXTURE_FILTER_MIP_LINEAR,
            r::RL_TEXTURE_WRAP_REPEAT,
        );
        r::rlUnloadFramebuffer(target.id);
        target.texture.id
    }
}

fn draw_cover_tri(shader_id: u32) {
    unsafe {
        let vao = r::rlLoadVertexArray();
        r::rlEnableShader(shader_id);
        r::rlEnableVertexArray(vao);
        r::rlDrawVertexArray(0, 3);
        r::rlDisableVertexArray();
        r::rlDisableShader();
        r::rlUnloadVertexArray(vao);
    }
}

const COVER_VS: &str = r#"
out vec2 at;
void main() {
    at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}
"#;

/// Seamless `48m x 48m` meadow patch texture (`element/meadow.rs` `PLOTS_FS`):
/// R = clump/light patch tone, G = blade tallness, B = organic lane raggedness, A = wildflower density.
const PLOTS_FS: &str = r#"
in vec2 at;
out vec4 finalColor;

float seed(ivec2 cell, ivec2 cells, uint salt) {
    uvec2 c = uvec2((cell + cells) % cells);
    uint k = (c.x * 374761393u) ^ (c.y * 668265263u) ^ (salt * 2246822519u);
    k = (k ^ (k >> 13u)) * 1274126177u;
    return float((k ^ (k >> 16u)) >> 8u) / 16777216.0;
}

float ripple(vec2 p, ivec2 cells, uint salt) {
    p *= vec2(cells);
    ivec2 i = ivec2(floor(p));
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(seed(i, cells, salt), seed(i + ivec2(1, 0), cells, salt), f.x),
               mix(seed(i + ivec2(0, 1), cells, salt), seed(i + ivec2(1, 1), cells, salt), f.x), f.y);
}

vec2 wander(vec2 p) {
    return p + (vec2(ripple(p, ivec2(34), 1u), ripple(p, ivec2(34), 2u)) - 0.5) * 0.030
             + (vec2(ripple(p, ivec2(97), 3u), ripple(p, ivec2(97), 4u)) - 0.5) * 0.010;
}

float clumpAt(vec2 p) {
    p = wander(p);
    return smoothstep(0.565, 0.605, ripple(p, ivec2(23, 37), 5u) * 0.60 + ripple(p, ivec2(53, 83), 6u) * 0.40);
}

void main() {
    float clump = clumpAt(at);
    float dark = clump;
    for (int k = 1; k <= 10; k++) {
        float away = float(k) * 0.12;
        dark = max(dark, clumpAt(at - CAMERA_SIDE * (away / PLOTS)) * (1.0 - away / 1.32));
    }
    vec2 p = wander(at);
    float light = smoothstep(0.10, 0.84, ripple(p, ivec2(5, 8), 7u) * 0.42 + ripple(p, ivec2(13, 21), 8u) * 0.58);
    float tone = light * (1.0 - 0.74 * dark) + (ripple(at, ivec2(61, 97), 9u) - 0.5) * 0.20;
    float tall = 0.66 * clump + 0.34 * ripple(at, ivec2(47), 10u);
    float ragged = ripple(at, ivec2(101), 11u) * 0.6 + ripple(at, ivec2(128), 12u) * 0.4;
    float bloom = smoothstep(0.54, 0.82, ripple(p, ivec2(11), 13u)) * smoothstep(0.36, 0.76, ripple(at, ivec2(43), 14u));
    finalColor = vec4(tone, tall, ragged, bloom);
}
"#;

/// Renders the actual 3D turf blades from the MOBA camera angle onto a seamless `8m x 8m` painted carpet.
const CARPET_VS: &str = r#"
in vec4 vertexPosition;
in vec4 vertexTexCoord;
in vec4 vertexNormal;
in vec4 vertexColor;
uniform vec4 uCell[64];
out vec2 blade;
void main() {
    vec4 cell = uCell[gl_InstanceID];
    vec2 root = cell.xy + fract(vertexPosition.xy + cell.zw) * 4.0;
    vec2 across = vertexTexCoord.zw * (vertexTexCoord.y * vertexNormal.z * 0.06);
    vec3 at = meadowBlade(max(vertexTexCoord.x, 0.0), 0.44 * vertexPosition.w * 1.5, vertexNormal.xy * 2.0 - 1.0, across);
    vec2 seen = root + at.xz - CAMERA_SIDE * (at.y * CARPET_HIDES);
    blade = vec2(at.y / CARPET_HEIGHT, vertexNormal.w);
    gl_Position = vec4(seen / CARPET * 2.0 - 1.0, 0.5 - at.y, 1.0);
    if (vertexColor.a > 0.15) {
        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    }
}
"#;

const CARPET_FS: &str = r#"
in vec2 blade;
out vec4 finalColor;
void main() {
    finalColor = vec4(blade, 0.0, 1.0);
}
"#;

/// Live instanced velvet meadow + 22 tall-grass MOBA stealth bushes vertex shader.
const MEADOW_VS: &str = r#"
in vec4 vertexPosition; // root in 4m square, chance, length/1.5
in vec4 vertexTexCoord; // blades: [along, signed_half_w, across_x, across_z]; others: offset
in vec4 vertexNormal;   // lean (0.5 upright), width, lightness
in vec4 vertexColor;    // rgb = own colour; a: 0 blade, 0.25 pebble, 0.5 flower, 1.0 bush plume

uniform mat4 mvp;
uniform mat4 lightVP;
uniform vec4 uCell[64];     // [cell_x, cell_z, shift_u, shift_v]
uniform sampler2D uWorldMap; // R=terrain_y, G=grass_len (0.48 meadow, 1.58 bush), B=road_wear, A=biome_industry
uniform sampler2D uPlots;    // R=tone, G=tallness, B=ragged, A=flowers
uniform sampler2D uShadow;   // 2048x2048 packed 24-bit directional shadow map
uniform vec4 uHeroPos;       // xyz = hero world pos, w = time
uniform vec4 uFocus;         // xz = camera focus, y = blade_spread

out vec3 vPaint;

const vec3 SUN_DIR = normalize(vec3(-0.56053, 0.74070, -0.37035));
const float LEAST = 0.22;

float sunAt(vec3 at) {
    vec3 q = (lightVP * vec4(at, 1.0)).xyz * 0.5 + 0.5;
    if (q.x < 0.004 || q.x > 0.996 || q.y < 0.004 || q.y > 0.996 || q.z > 0.999) {
        return 1.0;
    }
    float d = dot(texture(uShadow, q.xy).rgb, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0));
    return step(q.z - 0.0024, d);
}

vec2 windAt(vec2 root, float chance, float t) {
    const vec2 WIND = vec2(-0.80, -0.60);
    const vec2 CROSS = vec2(0.60, -0.80);
    float along = dot(root, WIND);
    float across = dot(root, CROSS);
    float swell = sin(along * 0.42 - t * 1.08 + 1.4 * sin(across * 0.20 + t * 0.22));
    float ripple = sin(along * 1.50 + across * 0.85 - t * 2.15 + chance * 2.8);
    return WIND * (0.06 + 0.065 * swell) + CROSS * (0.026 * ripple);
}

void main() {
    vPaint = vec3(0.0);
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);

    vec4 cell = uCell[gl_InstanceID];
    vec2 root = cell.xy + fract(vertexPosition.xy + cell.zw) * 4.0;
    float chance = fract(vertexPosition.z + cell.z * 5.7 + cell.w * 3.1);

    // Sample single world height/grass/road/biome half-float lookup map [-116..+116]
    vec2 mapUv = clamp((root + 116.0) / 232.0, vec2(0.5 / 512.0), vec2(511.5 / 512.0));
    vec4 map = texture(uWorldMap, mapUv);
    vec4 plot = texture(uPlots, root / PLOTS);

    bool litter = vertexColor.a > 0.15 && vertexColor.a < 0.40;
    bool flower = vertexColor.a > 0.40 && vertexColor.a < 0.75;
    bool plume  = vertexColor.a > 0.75;

    float road = map.b;
    float industry = map.a;
    float isBush = smoothstep(0.75, 1.15, map.g);
    float worn = road + (plot.b - 0.5) * 0.46;
    float rim = smoothstep(0.32, 0.48, worn) * mix(1.0, 0.06, smoothstep(0.56, 0.82, worn));

    // Wildflowers grow on Blue meadow (not on road or industrial slag), plumes inside MOBA tall-grass bushes, pebbles on lane rims
    if (flower && (chance > plot.a * (1.0 - industry * 0.75) || isBush > 0.35 || road > 0.25)) {
        return;
    }
    if (plume && (isBush < 0.35 || chance > 0.65 * isBush)) {
        return;
    }
    if (litter && (road < 0.02 || isBush > 0.1 || chance > rim)) {
        return;
    }

    // Slope steepness & normal from adjacent texels (skip sheer cliffs!)
    float dpx = texture(uWorldMap, mapUv + vec2(1.0 / 512.0, 0.0)).r - map.r;
    float dpz = texture(uWorldMap, mapUv + vec2(0.0, 1.0 / 512.0)).r - map.r;
    if (map.g < 0.04 + 0.65 * LEAST * plot.b || (dpx * dpx + dpz * dpz) > 0.16) {
        return;
    }

    float baseLen = max(map.g, LEAST);
    float size = baseLen * min(vertexPosition.w * 1.5 * (0.78 + 0.44 * plot.g), 1.35);
    // WIDE, SOFT DOTA 2 ROAD-EDGE FEATHERING:
    // Both blade density (`chance` fade) AND blade height taper smoothly across the 3.5m road shoulder!
    // Zero sharp serrated cliff edge between grass and dusty lane!
    if (road > 0.02 && isBush < 0.1) {
        float softFade = 1.0 - smoothstep(0.14, 0.72, worn);
        if (!litter && chance > softFade) {
            return;
        }
        size *= mix(0.38, 1.0, softFade);
    }
    if (litter) {
        size = 0.0;
    } else if (size < 0.05) {
        return;
    }

    // Real-time hero-foot grass parting (strong & dramatic inside all 22 MOBA stealth bushes!)
    // When `uFocus.w > 0.5` (Hero Select stage), keep the mossy stone pedestal completely clear of grass!
    vec2 fromHero = root - uHeroPos.xz;
    float heroDist = length(fromHero);
    if (uFocus.w > 0.5 && heroDist < 2.25) {
        return;
    }
    float partRad = mix(1.15, 1.85, isBush);
    float partAmt = 1.0 - smoothstep(0.15, partRad, heroDist);
    vec2 partDir = (heroDist > 0.02) ? (fromHero / heroDist) : vec2(0.0, 1.0);
    vec2 partBend = partDir * (partAmt * mix(0.95, 1.55, isBush));

    vec3 foot = vec3(root.x, map.r, root.y);
    float along = max(vertexTexCoord.x, 0.0);
    vec2 wind = windAt(root, chance, uHeroPos.w) * mix(1.0, 1.35, isBush);
    vec2 bend = (vertexNormal.xy * 2.0 - 1.0) + wind + partBend;

    vec3 at;
    if (litter) {
        at = vertexTexCoord.yzw * 0.25 + vec3(0.0, 0.030, 0.0);
    } else if (flower) {
        at = meadowBlade(1.0, size, bend, vec2(0.0)) + vertexTexCoord.yzw * 0.0625;
    } else {
        float widen = mix(1.0, 1.32, isBush);
        vec2 across = vertexTexCoord.zw * (vertexTexCoord.y * vertexNormal.z * uFocus.y * widen);
        at = meadowBlade(along, size, bend, across);
    }
    at += foot - vec3(0.0, 0.035, 0.0);

    // Paint blade in exact colour of its patch (zero visual seam with painted carpet underneath!)
    vec3 baseGrass = meadowTone(industry, isBush);
    vec3 grass = meadowPatch(baseGrass, plot.r) * (0.95 + 0.09 * vertexNormal.w);
    vec3 color = grass * mix(vec3(0.86, 0.89, 0.94), vec3(1.10, 1.08, 0.96), along);
    // Darken parted understory slightly when hero pushes tall blades aside
    color *= 1.0 - 0.38 * partAmt * (1.0 - along);

    if (litter) {
        color = vertexColor.rgb * mix(vec3(1.0), vec3(0.84, 0.72, 0.64), industry);
    } else if (flower) {
        color = vertexColor.rgb;
    } else if (plume) {
        vec3 plumeTint = mix(vertexColor.rgb, vec3(0.92, 0.74, 0.46), industry);
        color = mix(color, plumeTint, smoothstep(0.18, 0.60, along));
    }

    // Slope + real directional shadow map (`uShadow`) lighting!
    vec3 N = normalize(vec3(-dpx, 0.454, -dpz));
    float slopeSun = smoothstep(-0.18, 0.32, dot(N, SUN_DIR));
    float sun = sunAt(foot + vec3(0.0, 0.14 + isBush * 0.25, 0.0)) * slopeSun;
    vec3 light = mix(vec3(0.50, 0.63, 0.71), vec3(1.02, 1.00, 0.93), sun);
    color *= light;

    // Gentle distance mist matching terrain
    float dist = length(foot.xz - uFocus.xz);
    float haze = smoothstep(70.0, 175.0, dist) * 0.34;
    vec3 mistCol = mix(vec3(0.69, 0.85, 0.84), vec3(0.84, 0.76, 0.70), industry * 0.55);
    color = mix(color, mistCol, haze);

    vPaint = color;
    gl_Position = mvp * vec4(at, 1.0);
}
"#;

const MEADOW_FS: &str = r#"
in vec3 vPaint;
out vec4 finalColor;
void main() {
    finalColor = vec4(vPaint, 1.0);
}
"#;

fn sow_plots() -> u32 {
    let sh = compile_shader(COVER_VS, &format!("{MEADOW_SHARED_GLSL}{PLOTS_FS}"));
    let tex = painted_square(512, || {
        draw_cover_tri(sh.id);
    });
    unsafe { r::UnloadShader(sh) };
    tex
}

fn weave_carpet(sheet: &Sheet) -> u32 {
    let sh = compile_shader(&format!("{MEADOW_SHARED_GLSL}{CARPET_VS}"), CARPET_FS);
    let loc_cell = unsafe { r::GetShaderLocation(sh, c"uCell".as_ptr()) };
    let across = (CARPET_SPAN / CELL) as i32;
    let cells: Vec<[f32; 4]> = (-1..=across)
        .flat_map(|cz| (-1..=across).map(move |cx| (cx, cz)))
        .map(|(cx, cz)| {
            let [u, v] = cell_shift(cx.rem_euclid(across) + 40, cz.rem_euclid(across) + 40);
            [cx as f32 * CELL, cz as f32 * CELL, u, v]
        })
        .collect();
    let tex = painted_square(1024, || unsafe {
        r::rlEnableShader(sh.id);
        r::rlSetUniform(
            loc_cell,
            cells.as_ptr().cast(),
            r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
            cells.len() as i32,
        );
        sheet.draw(0, cells.len());
        r::rlDisableShader();
    });
    unsafe { r::UnloadShader(sh) };
    tex
}

fn build_world_map_tex() -> u32 {
    let side = WORLD_MAP_SIDE as usize;
    let mut texels = Vec::with_capacity(side * side);
    let span = SCENIC_HALF * 2.0;

    for j in 0..side {
        let z = -SCENIC_HALF + (j as f32 / (side - 1) as f32) * span;
        for i in 0..side {
            let x = -SCENIC_HALF + (i as f32 / (side - 1) as f32) * span;
            let y = terrain_y(x, z);
            let ind = biome_industry(x, z);
            let road = road_wear_at(x, z);
            let (bw, _) = bush_weight_at(x, z);
            let n = terrain_normal(x, z);

            let grass_len = if x.abs() > PLAYABLE_HALF + 10.0
                || z.abs() > PLAYABLE_HALF + 10.0
                || y < riftwatch::world_spec::WATER_SURFACE_Y + 0.48
                || n[1] < 0.78
            {
                0.0
            } else if bw > 0.05 {
                let var = 0.90 + 0.20 * vnoise(x * 0.7, z * 0.7);
                (1.56 * bw * var).clamp(0.62, 1.72)
            } else {
                // Calm short Dota 2 pasture (`0.18..0.30m`) — lets heroes, lanes & 22 tall-grass bushes pop!
                let patch = 0.80 + 0.40 * vnoise(x * 0.12 + 3.0, z * 0.12 - 2.0);
                (0.24 * patch).clamp(0.15, 0.32)
            };

            texels.push([half(y), half(grass_len), half(road), half(ind)]);
        }
    }

    let id = unsafe {
        r::rlLoadTexture(
            texels.as_ptr().cast(),
            WORLD_MAP_SIDE,
            WORLD_MAP_SIDE,
            r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 as i32,
            1,
        )
    };
    assert!(id > 0, "Failed to upload RGBA16F world grass lookup map");
    set_tex_params(id, r::RL_TEXTURE_FILTER_LINEAR, r::RL_TEXTURE_WRAP_CLAMP);
    id
}

fn loc(sh: r::Shader, name: &CStr) -> i32 {
    unsafe { r::GetShaderLocation(sh, name.as_ptr()) }
}

pub struct Meadow {
    sheet: Sheet,
    shader: r::Shader,
    pub plots_tex: u32,
    pub carpet_tex: u32,
    world_map_tex: u32,
    spread: f32,

    loc_mvp: i32,
    loc_light_vp: i32,
    loc_cell: i32,
    loc_world_map: i32,
    loc_plots: i32,
    loc_shadow: i32,
    loc_hero: i32,
    loc_focus: i32,
}

pub struct MeadowFrame {
    pub focus: [f32; 3],
    pub cam_dist: f32,
    pub hero_pos: [f32; 3],
    pub time: f32,
    pub clear_hero_pedestal: bool,
    pub light_vp: r::Matrix,
    pub shadow_tex_id: u32,
}

impl Meadow {
    pub fn new() -> Self {
        #[cfg(feature = "gizlet-os")]
        let (sowing, spread) = (&LITE, SPREAD_LITE);
        #[cfg(not(feature = "gizlet-os"))]
        let (sowing, spread) = (&FULL, SPREAD);

        let full_sheet = Sheet::upload(&Turf::grow(&FULL));
        let plots_tex = sow_plots();
        let carpet_tex = weave_carpet(&full_sheet);

        #[cfg(feature = "gizlet-os")]
        let sheet = {
            drop(full_sheet);
            Sheet::upload(&Turf::grow(sowing))
        };
        #[cfg(not(feature = "gizlet-os"))]
        let sheet = {
            let _ = sowing;
            full_sheet
        };

        let world_map_tex = build_world_map_tex();
        let shader = compile_shader(&format!("{MEADOW_SHARED_GLSL}{MEADOW_VS}"), MEADOW_FS);

        Self {
            loc_mvp: loc(shader, c"mvp"),
            loc_light_vp: loc(shader, c"lightVP"),
            loc_cell: loc(shader, c"uCell"),
            loc_world_map: loc(shader, c"uWorldMap"),
            loc_plots: loc(shader, c"uPlots"),
            loc_shadow: loc(shader, c"uShadow"),
            loc_hero: loc(shader, c"uHeroPos"),
            loc_focus: loc(shader, c"uFocus"),
            sheet,
            shader,
            plots_tex,
            carpet_tex,
            world_map_tex,
            spread,
        }
    }

    pub fn draw(&self, frame: &MeadowFrame) {
        let MeadowFrame {
            focus,
            cam_dist,
            hero_pos,
            time,
            clear_hero_pedestal,
            light_vp,
            shadow_tex_id,
        } = *frame;
        // From panoramic 94m Overview altitude, individual 4cm blades are sub-pixel; `uCarpet` paints the meadow cleanly!
        if cam_dist > 44.0 {
            return;
        }

        // Gather all `4m x 4m` cells within `VIEW` metres of `focus`, sorted front-to-back (+Z first)
        let cx0 = ((focus[0] - VIEW) / CELL).floor() as i32;
        let cx1 = ((focus[0] + VIEW) / CELL).ceil() as i32;
        let cz0 = ((focus[2] - VIEW) / CELL).floor() as i32;
        let cz1 = ((focus[2] + VIEW) / CELL).ceil() as i32;

        let mut cells: Vec<[f32; 4]> = Vec::with_capacity(192);
        for cz in (cz0..=cz1).rev() {
            let z = cz as f32 * CELL;
            if z < -PLAYABLE_HALF - 8.0 || z > PLAYABLE_HALF + 8.0 {
                continue;
            }
            for cx in cx0..=cx1 {
                let x = cx as f32 * CELL;
                if x < -PLAYABLE_HALF - 8.0 || x > PLAYABLE_HALF + 8.0 {
                    continue;
                }
                let mx = x + CELL * 0.5;
                let mz = z + CELL * 0.5;
                if (mx - focus[0]).hypot(mz - focus[2]) <= VIEW {
                    let [u, v] = cell_shift(cx, cz);
                    cells.push([x, z, u, v]);
                }
            }
        }
        if cells.is_empty() {
            return;
        }

        unsafe {
            r::rlDrawRenderBatchActive();
            let mvp = r::MatrixMultiply(r::rlGetMatrixModelview(), r::rlGetMatrixProjection());
            r::rlEnableShader(self.shader.id);
            r::rlSetUniformMatrix(self.loc_mvp, mvp);
            r::rlSetUniformMatrix(self.loc_light_vp, light_vp);

            let hero_u = [hero_pos[0], hero_pos[1], hero_pos[2], time];
            let focus_u = [
                focus[0],
                self.spread,
                focus[2],
                if clear_hero_pedestal { 1.0 } else { 0.0 },
            ];
            r::rlSetUniform(
                self.loc_hero,
                hero_u.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
                1,
            );
            r::rlSetUniform(
                self.loc_focus,
                focus_u.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
                1,
            );

            for (slot, loc_i, tex_id) in [
                (0, self.loc_world_map, self.world_map_tex),
                (1, self.loc_plots, self.plots_tex),
                (2, self.loc_shadow, shadow_tex_id),
            ] {
                if loc_i >= 0 {
                    r::rlActiveTextureSlot(slot);
                    r::rlEnableTexture(tex_id);
                    r::rlSetUniform(
                        loc_i,
                        (&slot as *const i32).cast(),
                        r::ShaderUniformDataType::SHADER_UNIFORM_INT as i32,
                        1,
                    );
                }
            }
            r::rlActiveTextureSlot(0);

            r::rlDisableBackfaceCulling();
            r::rlDisableColorBlend();
            for chunk in cells.chunks(64) {
                r::rlSetUniform(
                    self.loc_cell,
                    chunk.as_ptr().cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
                    chunk.len() as i32,
                );
                self.sheet.draw(0, chunk.len()); // dense velvet grass blades + wildflowers
                self.sheet.draw(1, chunk.len()); // stealth tall-grass plumes
                self.sheet.draw(2, chunk.len()); // subtle organic lane-rim pebbles
            }
            r::rlEnableColorBlend();
            r::rlEnableBackfaceCulling();
            r::rlDisableShader();
        }
    }
}

impl Drop for Meadow {
    fn drop(&mut self) {
        unsafe {
            r::UnloadShader(self.shader);
            r::rlUnloadTexture(self.plots_tex);
            r::rlUnloadTexture(self.carpet_tex);
            r::rlUnloadTexture(self.world_map_tex);
        }
    }
}
