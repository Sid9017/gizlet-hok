//! Pure-Matte Storybook Gouache 3D Renderer for Emerald Gorge Milestone 1:
//! - Pass 1: Texel-snapped `2048x2048` directional PCF soft shadow map (`rt_shadow`)
//! - Pass 2: 3D World into `rt_scene` (painted `uCarpet`+`uPlots` terrain, Cycles-AO props,
//!   306 blades/m² `element`-grade instanced velvet grass & 22 tall-grass stealth bushes, jade river)
//! - Pass 3: Fullscreen `vivid()` gouache grading + optional subtle wide-angle barrel lens (`F5`)
//! - Pass 4: Crisp 2D HUD directly on the screen framebuffer (zero HUD distortion!)

pub mod glb;
pub mod hud;
pub mod meadow;
pub mod shaders;
pub mod standins;
pub mod terrain;

use crate::render::glb::{load_glb_file, upload_raw_mesh};
use crate::render::meadow::{Meadow, MeadowFrame};
use crate::render::shaders::{
    MEADOW_SHARED_GLSL, POST_FS, POST_VS, PROP_FS, PROP_VS, SHADOW_FS, SHADOW_VS, TERRAIN_FS,
    TERRAIN_VS, WATER_FS, WATER_VS, compile_shader,
};
use crate::render::standins::{StandinModel, build_hero_standin, build_standin};
use crate::render::terrain::TerrainGeometry;
use raylib_sys as r;
use riftwatch::sim::{CameraMode, StealthState, WorldSim};
use riftwatch::world_spec::{AssetKind, HERO_SELECT_PEDESTAL, lantern_lights, terrain_y};
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::Path;

pub const DEFAULT_WIDTH: i32 = 1280;
pub const DEFAULT_HEIGHT: i32 = 720;

const SHADOW_SIZE: i32 = 2048;
const SHADOW_EXTENT: f32 = 26.0;
const SHADOW_DIST: f32 = 48.0;
const SHADOW_NEAR: f32 = 1.0;
const SHADOW_FAR: f32 = 130.0;
/// Subtle wide-angle optical barrel curvature in `MobaPlay` (toggleable with `F5` / `Select`).
const BARREL_K: f32 = 0.022;

enum LoadedAsset {
    TripoGlb {
        model: r::Model,
        texture: r::Texture2D,
        mat_class: i32,
        casts_shadow: bool,
    },
    Standin(Box<StandinModel>),
}

impl LoadedAsset {
    fn unload(self) {
        match self {
            Self::TripoGlb { model, texture, .. } => unsafe {
                r::UnloadTexture(texture);
                r::UnloadModel(model);
            },
            Self::Standin(s) => s.unload(),
        }
    }
}

pub struct Renderer {
    shadow_shader: r::Shader,
    terrain_shader: r::Shader,
    prop_shader: r::Shader,
    water_shader: r::Shader,
    post_shader: r::Shader,

    tex_meadow: r::Texture2D,
    tex_stone: r::Texture2D,
    tex_cliff: r::Texture2D,
    tex_gold: r::Texture2D,

    rt_shadow: r::RenderTexture2D,
    rt_scene: r::RenderTexture2D,
    rt_w: i32,
    rt_h: i32,
    post_vao: u32,

    terrain: TerrainGeometry,
    meadow: Meadow,
    assets: HashMap<AssetKind, LoadedAsset>,
    hero_model: r::Model,

    // Cached uniform locations
    loc_s_light_vp: i32,

    loc_t_light_vp: i32,
    loc_t_stone: i32,
    loc_t_cliff: i32,
    loc_t_gold: i32,
    loc_t_carpet: i32,
    loc_t_plots: i32,
    loc_t_shadow: i32,
    loc_t_cam: i32,
    loc_t_focus: i32,
    loc_t_lantern0: i32,
    loc_t_lantern1: i32,

    loc_p_light_vp: i32,
    loc_p_shadow: i32,
    loc_p_tint: i32,
    loc_p_params: i32,
    loc_p_lantern0: i32,
    loc_p_lantern1: i32,

    loc_w_light_vp: i32,
    loc_w_shadow: i32,
    loc_w_time: i32,
    loc_w_focus: i32,

    loc_post_scene: i32,
    loc_post_lens: i32,
}

fn load_tex(path: &Path, repeat: bool) -> r::Texture2D {
    let c = CString::new(path.to_string_lossy().as_bytes()).expect("tex path nul");
    unsafe {
        let mut t = r::LoadTexture(c.as_ptr());
        assert!(t.id != 0, "Missing texture: {}", path.display());
        r::GenTextureMipmaps(&mut t);
        r::SetTextureFilter(t, r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
        let wrap = if repeat {
            r::TextureWrap::TEXTURE_WRAP_REPEAT as i32
        } else {
            r::TextureWrap::TEXTURE_WRAP_CLAMP as i32
        };
        r::SetTextureWrap(t, wrap);
        t
    }
}

fn load_scene_rt(w: i32, h: i32) -> r::RenderTexture2D {
    unsafe {
        let rt = r::LoadRenderTexture(w.max(1), h.max(1));
        r::SetTextureFilter(rt.texture, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        r::SetTextureWrap(rt.texture, r::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
        rt
    }
}

fn loc(sh: r::Shader, name: &CStr) -> i32 {
    unsafe { r::GetShaderLocation(sh, name.as_ptr()) }
}

fn set_vec4(sh: r::Shader, l: i32, v: [f32; 4]) {
    if l >= 0 {
        unsafe {
            r::SetShaderValue(
                sh,
                l,
                v.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
            );
        }
    }
}

fn set_f32(sh: r::Shader, l: i32, v: f32) {
    if l >= 0 {
        unsafe {
            r::SetShaderValue(
                sh,
                l,
                (&v as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
        }
    }
}

fn set_mat(sh: r::Shader, l: i32, m: r::Matrix) {
    if l >= 0 {
        unsafe { r::SetShaderValueMatrix(sh, l, m) };
    }
}

fn bind_tex_slot(sh: r::Shader, l: i32, slot: i32, tex_id: u32) {
    if l < 0 {
        return;
    }
    unsafe {
        r::rlActiveTextureSlot(slot);
        r::rlEnableTexture(tex_id);
        r::rlActiveTextureSlot(0);
        r::SetShaderValue(
            sh,
            l,
            (&slot as *const i32).cast(),
            r::ShaderUniformDataType::SHADER_UNIFORM_INT as i32,
        );
    }
}

fn v3_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn v3_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn v3_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn v3_norm(v: [f32; 3]) -> [f32; 3] {
    let l = v3_dot(v, v).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// Texel-snapped directional orthographic shadow VP matching `element/src/bin/hero3d/gouache.rs`.
fn build_snapped_light_vp(target: [f32; 3]) -> r::Matrix {
    let sun = v3_norm([-0.56053, 0.74070, -0.37035]);
    let up = [0.0, 1.0, 0.0];
    let right = v3_norm(v3_cross(up, sun));
    let cam_up = v3_norm(v3_cross(sun, right));
    let texel_world = (2.0 * SHADOW_EXTENT) / SHADOW_SIZE as f32;
    let sx = (v3_dot(target, right) / texel_world).floor() * texel_world;
    let sy = (v3_dot(target, cam_up) / texel_world).floor() * texel_world;
    let sz = v3_dot(target, sun);
    let snapped = [
        right[0] * sx + cam_up[0] * sy + sun[0] * sz,
        right[1] * sx + cam_up[1] * sy + sun[1] * sz,
        right[2] * sx + cam_up[2] * sy + sun[2] * sz,
    ];
    let pos = [
        snapped[0] + sun[0] * SHADOW_DIST,
        snapped[1] + sun[1] * SHADOW_DIST,
        snapped[2] + sun[2] * SHADOW_DIST,
    ];
    unsafe {
        let view = r::MatrixLookAt(
            r::Vector3 { x: pos[0], y: pos[1], z: pos[2] },
            r::Vector3 { x: snapped[0], y: snapped[1], z: snapped[2] },
            r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
        );
        let proj = r::MatrixOrtho(
            -SHADOW_EXTENT as f64,
            SHADOW_EXTENT as f64,
            -SHADOW_EXTENT as f64,
            SHADOW_EXTENT as f64,
            SHADOW_NEAR as f64,
            SHADOW_FAR as f64,
        );
        r::MatrixMultiply(view, proj)
    }
}

/// Temporarily swaps a model's shader to `shadow_shader` for the depth pass.
unsafe fn draw_model_shadow(model: r::Model, shadow_sh: r::Shader, pos: r::Vector3, deg: f32, scale: r::Vector3) {
    let white = r::Color { r: 255, g: 255, b: 255, a: 255 };
    unsafe {
        let orig = (*model.materials).shader;
        (*model.materials).shader = shadow_sh;
        r::DrawModelEx(
            model,
            pos,
            r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
            deg,
            scale,
            white,
        );
        (*model.materials).shader = orig;
    }
}

impl Renderer {
    pub fn new(asset_root: &Path) -> Self {
        let shadow_shader = compile_shader(SHADOW_VS, SHADOW_FS);
        let terrain_shader = compile_shader(TERRAIN_VS, &format!("{MEADOW_SHARED_GLSL}{TERRAIN_FS}"));
        let prop_shader = compile_shader(PROP_VS, PROP_FS);
        let water_shader = compile_shader(WATER_VS, WATER_FS);
        let post_shader = compile_shader(POST_VS, POST_FS);

        let rt_shadow = unsafe {
            let rt = r::LoadRenderTexture(SHADOW_SIZE, SHADOW_SIZE);
            r::SetTextureFilter(rt.texture, r::TextureFilter::TEXTURE_FILTER_POINT as i32);
            r::SetTextureWrap(rt.texture, r::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            rt
        };
        let (rw, rh) = unsafe { (r::GetRenderWidth().max(1), r::GetRenderHeight().max(1)) };
        let rt_scene = load_scene_rt(rw, rh);
        let post_vao = unsafe { r::rlLoadVertexArray() };

        let tex_dir = asset_root.join("textures");
        let tex_meadow = load_tex(&tex_dir.join("tex_meadow_gouache.png"), true);
        let tex_stone = load_tex(&tex_dir.join("tex_stone_moss_gouache.png"), true);
        let tex_cliff = load_tex(&tex_dir.join("tex_cliff_strata_gouache.png"), true);
        let tex_gold = load_tex(&tex_dir.join("tex_alpine_gold_gouache.png"), true);

        let meadow = Meadow::new();
        let terrain = TerrainGeometry::build(terrain_shader, water_shader);
        for m in &terrain.ground_chunks {
            unsafe {
                (*(*m.materials).maps).texture = tex_meadow;
            }
        }

        // Load reused element Tripo GLBs + 21 Milestone 1 custom slots (auto-swaps when GLBs arrive!)
        let props_dir = asset_root.join("scene/props");
        let mut assets = HashMap::new();
        let all_kinds = [
            AssetKind::Elem01DolmenArch,
            AssetKind::Elem02LanternCairn,
            AssetKind::Elem03LanternShrine,
            AssetKind::Elem06CliffTree,
            AssetKind::Elem07MossyBoulder,
            AssetKind::Elem08DewBasin,
            AssetKind::Elem11RiverPebbles,
            AssetKind::Elem19LilyPad,
            AssetKind::Elem23EarthCliff,
            AssetKind::Elem24WetFissure,
            AssetKind::Elem25CanopyTree,
            AssetKind::Elem27Waterwheel,
            AssetKind::Elem27WaterwheelForks,
            AssetKind::Elem40DryStoneStair,
            AssetKind::Elem41AlpinePine,
            AssetKind::Elem42CliffButtress,
            AssetKind::Elem44TimberBridge,
            AssetKind::Elem50CattailReeds,
            AssetKind::Elem54CurvedWall,
            AssetKind::Elem56ChimePad, // loaded strictly for dynamic Hero Select stage pedestal!
            AssetKind::Bb01BlueTower,
            AssetKind::Bb02BlueNexus,
            AssetKind::Bb03BlueFountain,
            AssetKind::Bb04BlueHighgroundGate,
            AssetKind::Rb01RedTower,
            AssetKind::Rb02RedNexus,
            AssetKind::Rb03RedForgeFountain,
            AssetKind::Rb04RedHighgroundGate,
            AssetKind::Re01RedBrickWall,
            AssetKind::Re02RedIronStair,
            AssetKind::Re03RedTrussBridge,
            AssetKind::Re04RedChimney,
            AssetKind::Re05RedSlagCliff,
            AssetKind::Re06RedPipeArch,
            AssetKind::Re07RedSlagBoulder,
            AssetKind::Re08RedGearScrap,
            AssetKind::Re09RedLampPost,
            AssetKind::Re10RedCharredTree,
            AssetKind::Re11RedDryReeds,
            AssetKind::Re12RedSteamVent,
            AssetKind::Pr01RedSteamValve,
        ];

        for kind in all_kinds {
            let stem = kind.file_stem();
            let glb_path = props_dir.join(format!("{stem}.glb"));
            let rgba_path = props_dir.join(format!("{stem}_rgba.png"));
            if glb_path.is_file()
                && rgba_path.is_file()
                && let Some(raw) = load_glb_file(&glb_path)
            {
                let mesh = upload_raw_mesh(&raw, None);
                let texture = load_tex(&rgba_path, false);
                let model = unsafe {
                    let m = r::LoadModelFromMesh(mesh);
                    (*m.materials).shader = prop_shader;
                    (*(*m.materials).maps).texture = texture;
                    m
                };
                let casts_shadow = !matches!(kind, AssetKind::Elem19LilyPad | AssetKind::Elem11RiverPebbles);
                assets.insert(
                    kind,
                    LoadedAsset::TripoGlb {
                        model,
                        texture,
                        mat_class: kind.mat_class(),
                        casts_shadow,
                    },
                );
            } else {
                assets.insert(kind, LoadedAsset::Standin(Box::new(build_standin(kind, prop_shader))));
            }
        }

        let hero_model = build_hero_standin(prop_shader);

        Self {
            loc_s_light_vp: loc(shadow_shader, c"lightVP"),
            loc_t_light_vp: loc(terrain_shader, c"lightVP"),
            loc_t_stone: loc(terrain_shader, c"uTexStone"),
            loc_t_cliff: loc(terrain_shader, c"uTexCliff"),
            loc_t_gold: loc(terrain_shader, c"uTexGold"),
            loc_t_carpet: loc(terrain_shader, c"uCarpet"),
            loc_t_plots: loc(terrain_shader, c"uPlots"),
            loc_t_shadow: loc(terrain_shader, c"uShadow"),
            loc_t_cam: loc(terrain_shader, c"uCamPos"),
            loc_t_focus: loc(terrain_shader, c"uFocus"),
            loc_t_lantern0: loc(terrain_shader, c"uLantern0"),
            loc_t_lantern1: loc(terrain_shader, c"uLantern1"),
            loc_p_light_vp: loc(prop_shader, c"lightVP"),
            loc_p_shadow: loc(prop_shader, c"uShadow"),
            loc_p_tint: loc(prop_shader, c"uTint"),
            loc_p_params: loc(prop_shader, c"uParams"),
            loc_p_lantern0: loc(prop_shader, c"uLantern0"),
            loc_p_lantern1: loc(prop_shader, c"uLantern1"),
            loc_w_light_vp: loc(water_shader, c"lightVP"),
            loc_w_shadow: loc(water_shader, c"uShadow"),
            loc_w_time: loc(water_shader, c"uTime"),
            loc_w_focus: loc(water_shader, c"uFocus"),
            loc_post_scene: loc(post_shader, c"uSceneColor"),
            loc_post_lens: loc(post_shader, c"uLens"),
            shadow_shader,
            terrain_shader,
            prop_shader,
            water_shader,
            post_shader,
            tex_meadow,
            tex_stone,
            tex_cliff,
            tex_gold,
            rt_shadow,
            rt_scene,
            rt_w: rw,
            rt_h: rh,
            post_vao,
            terrain,
            meadow,
            assets,
            hero_model,
        }
    }

    fn ensure_scene_rt(&mut self) {
        let (rw, rh) = unsafe { (r::GetRenderWidth().max(1), r::GetRenderHeight().max(1)) };
        if rw != self.rt_w || rh != self.rt_h {
            unsafe { r::UnloadRenderTexture(self.rt_scene) };
            self.rt_scene = load_scene_rt(rw, rh);
            self.rt_w = rw;
            self.rt_h = rh;
        }
    }

    pub fn draw(&mut self, sim: &WorldSim) {
        self.ensure_scene_rt();

        let (eye, target, fovy) = sim.camera_pose();
        let cam_dist = {
            let d = v3_sub(eye, target);
            v3_dot(d, d).sqrt()
        };
        let cam = r::Camera3D {
            position: r::Vector3 { x: eye[0], y: eye[1], z: eye[2] },
            target: r::Vector3 { x: target[0], y: target[1], z: target[2] },
            up: r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
            fovy,
            projection: r::CameraProjection::CAMERA_PERSPECTIVE as i32,
        };

        let hero = sim.hero();
        let (hx, hy, hz, hyaw, alpha) = if sim.camera_mode == CameraMode::HeroSelectStage {
            let (px, pz) = HERO_SELECT_PEDESTAL;
            (
                px,
                terrain_y(px, pz) + 0.36,
                pz,
                -std::f32::consts::FRAC_PI_4 * 3.0 + (sim.time * 0.45).sin() * 0.25,
                1.0,
            )
        } else {
            let a = match sim.stealth {
                StealthState::HiddenInBush(_) => 0.58,
                _ => 1.0,
            };
            let stride_bob = if sim.current_speed > 0.2 {
                (sim.stride_phase * std::f32::consts::TAU * 2.0).sin().abs() * 0.08
            } else {
                0.0
            };
            (sim.hero_pos.x, sim.hero_y + stride_bob, sim.hero_pos.z, sim.hero_yaw, a)
        };

        // ====================================================================
        // PASS 1: 2048x2048 Texel-Snapped Directional Soft Shadow Map
        // ====================================================================
        let light_vp = build_snapped_light_vp(target);
        let shadow_reach = SHADOW_EXTENT + 10.0;
        unsafe {
            r::BeginTextureMode(self.rt_shadow);
            r::ClearBackground(r::Color { r: 255, g: 255, b: 255, a: 255 });
            r::rlEnableDepthTest();
            r::rlDisableBackfaceCulling();
            r::rlDisableColorBlend();
            set_mat(self.shadow_shader, self.loc_s_light_vp, light_vp);

            for p in &sim.props {
                if (p.x - target[0]).hypot(p.z - target[2]) > shadow_reach {
                    continue;
                }
                let Some(asset) = self.assets.get(&p.kind) else {
                    continue;
                };
                let pos = r::Vector3 { x: p.x, y: p.y, z: p.z };
                let scale = r::Vector3 { x: p.scale[0], y: p.scale[1], z: p.scale[2] };
                let deg = p.yaw.to_degrees();
                match asset {
                    LoadedAsset::TripoGlb { model, casts_shadow: true, .. } => {
                        draw_model_shadow(*model, self.shadow_shader, pos, deg, scale);
                    }
                    LoadedAsset::Standin(st) => {
                        draw_model_shadow(st.body, self.shadow_shader, pos, deg, scale);
                    }
                    _ => {}
                }
            }

            // Hero casts a crisp directional shadow too!
            if (hx - target[0]).hypot(hz - target[2]) <= shadow_reach {
                draw_model_shadow(
                    self.hero_model,
                    self.shadow_shader,
                    r::Vector3 { x: hx, y: hy, z: hz },
                    hyaw.to_degrees(),
                    r::Vector3 { x: hero.height_m, y: hero.height_m, z: hero.height_m },
                );
            }

            // Dynamic Hero Select stone pedestal casts shadow ONLY in HeroSelectStage
            if sim.camera_mode == CameraMode::HeroSelectStage
                && let Some(LoadedAsset::TripoGlb { model, .. }) = self.assets.get(&AssetKind::Elem56ChimePad)
            {
                let (px, pz) = HERO_SELECT_PEDESTAL;
                draw_model_shadow(
                    *model,
                    self.shadow_shader,
                    r::Vector3 { x: px, y: terrain_y(px, pz), z: pz },
                    0.0,
                    r::Vector3 { x: 1.4, y: 1.35, z: 1.4 },
                );
            }

            r::rlDrawRenderBatchActive();
            r::rlEnableColorBlend();
            r::rlEnableBackfaceCulling();
            r::EndTextureMode();
        }

        // ====================================================================
        // PASS 2: Full 3D Matte Gouache World -> `rt_scene`
        // ====================================================================
        let white = r::Color { r: 255, g: 255, b: 255, a: 255 };
        unsafe {
            r::BeginTextureMode(self.rt_scene);
            r::ClearBackground(r::Color { r: 162, g: 206, b: 210, a: 255 });
            r::BeginMode3D(cam);
            // Match `element`: disable backface culling so single-sided Tripo canopy leaves have zero seam cracks!
            r::rlDisableBackfaceCulling();
        }

        // Pick 2 closest glowing Dota 2 stairway/gate braziers for warm local firelight pools
        let mut best: [(f32, [f32; 4]); 2] = [(f32::INFINITY, [0.0; 4]), (f32::INFINITY, [0.0; 4])];
        for lpos in lantern_lights() {
            let d2 = (lpos[0] - target[0]).powi(2) + (lpos[2] - target[2]).powi(2);
            let entry = [lpos[0], lpos[1], lpos[2], 1.0];
            if d2 < best[0].0 {
                best[1] = best[0];
                best[0] = (d2, entry);
            } else if d2 < best[1].0 {
                best[1] = (d2, entry);
            }
        }
        let (lantern0, lantern1) = (best[0].1, best[1].1);

        // 2a. Terrain (painted `uCarpet` + `uPlots` + 4-layer Dota 2 feathered roads + wet cobble bank + PCF shadows)
        set_mat(self.terrain_shader, self.loc_t_light_vp, light_vp);
        set_vec4(self.terrain_shader, self.loc_t_cam, [eye[0], eye[1], eye[2], sim.time]);
        set_vec4(self.terrain_shader, self.loc_t_focus, [target[0], target[1], target[2], 0.0]);
        set_vec4(self.terrain_shader, self.loc_t_lantern0, lantern0);
        set_vec4(self.terrain_shader, self.loc_t_lantern1, lantern1);
        bind_tex_slot(self.terrain_shader, self.loc_t_stone, 1, self.tex_stone.id);
        bind_tex_slot(self.terrain_shader, self.loc_t_cliff, 2, self.tex_cliff.id);
        bind_tex_slot(self.terrain_shader, self.loc_t_gold, 3, self.tex_gold.id);
        bind_tex_slot(self.terrain_shader, self.loc_t_carpet, 4, self.meadow.carpet_tex);
        bind_tex_slot(self.terrain_shader, self.loc_t_plots, 5, self.meadow.plots_tex);
        bind_tex_slot(self.terrain_shader, self.loc_t_shadow, 6, self.rt_shadow.texture.id);
        for chunk in &self.terrain.ground_chunks {
            unsafe {
                r::DrawModel(*chunk, r::Vector3 { x: 0.0, y: 0.0, z: 0.0 }, 1.0, white);
            }
        }

        // 2b. Props & Buildings (Cycles AO + 9-tap PCF shadows + warm stairway braziers)
        set_mat(self.prop_shader, self.loc_p_light_vp, light_vp);
        set_vec4(self.prop_shader, self.loc_p_lantern0, lantern0);
        set_vec4(self.prop_shader, self.loc_p_lantern1, lantern1);
        bind_tex_slot(self.prop_shader, self.loc_p_shadow, 1, self.rt_shadow.texture.id);

        for p in &sim.props {
            let Some(asset) = self.assets.get(&p.kind) else {
                continue;
            };
            let pos = r::Vector3 { x: p.x, y: p.y, z: p.z };
            let scale = r::Vector3 { x: p.scale[0], y: p.scale[1], z: p.scale[2] };
            let deg = p.yaw.to_degrees();
            match asset {
                LoadedAsset::TripoGlb { model, mat_class, .. } => {
                    set_vec4(self.prop_shader, self.loc_p_tint, [p.tint[0], p.tint[1], p.tint[2], 1.0]);
                    set_vec4(self.prop_shader, self.loc_p_params, [*mat_class as f32, 1.0, target[0], target[2]]);
                    if p.spin_speed.abs() > 0.01 {
                        unsafe {
                            r::rlPushMatrix();
                            r::rlTranslatef(p.x, p.y, p.z);
                            r::rlRotatef(deg, 0.0, 1.0, 0.0);
                            r::rlRotatef((sim.time * p.spin_speed).to_degrees(), 0.0, 0.0, 1.0);
                            r::rlScalef(p.scale[0], p.scale[1], p.scale[2]);
                            r::DrawModel(*model, r::Vector3 { x: 0.0, y: 0.0, z: 0.0 }, 1.0, white);
                            r::rlPopMatrix();
                        }
                    } else {
                        unsafe {
                            r::DrawModelEx(
                                *model,
                                pos,
                                r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                                deg,
                                scale,
                                white,
                            );
                        }
                    }
                }
                LoadedAsset::Standin(st) => {
                    set_vec4(self.prop_shader, self.loc_p_tint, [p.tint[0], p.tint[1], p.tint[2], 1.0]);
                    set_vec4(self.prop_shader, self.loc_p_params, [st.mat_class as f32, 0.0, target[0], target[2]]);
                    unsafe {
                        r::DrawModelEx(st.body, pos, r::Vector3 { x: 0.0, y: 1.0, z: 0.0 }, deg, scale, white);
                    }
                    if let Some(em) = st.emissive {
                        set_vec4(self.prop_shader, self.loc_p_params, [3.0, 0.0, target[0], target[2]]);
                        unsafe {
                            r::DrawModelEx(em, pos, r::Vector3 { x: 0.0, y: 1.0, z: 0.0 }, deg, scale, white);
                        }
                    }
                    if let Some(sp) = st.spinner {
                        set_vec4(self.prop_shader, self.loc_p_params, [3.0, 0.0, target[0], target[2]]);
                        let bob = (sim.time * 2.1 + p.x * 0.2).sin() * 0.14;
                        let sp_pos = r::Vector3 {
                            x: p.x + st.spinner_offset[0] * p.scale[0],
                            y: p.y + (st.spinner_offset[1] + bob) * p.scale[1],
                            z: p.z + st.spinner_offset[2] * p.scale[2],
                        };
                        unsafe {
                            r::DrawModelEx(
                                sp,
                                sp_pos,
                                r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                                deg + sim.time * 55.0,
                                scale,
                                white,
                            );
                        }
                    }
                }
            }
        }

        // Dynamic Hero Select stone dais rendered ONLY during `CameraMode::HeroSelectStage` (NEVER on battlefield!)
        if sim.camera_mode == CameraMode::HeroSelectStage
            && let Some(LoadedAsset::TripoGlb { model, mat_class, .. }) = self.assets.get(&AssetKind::Elem56ChimePad)
        {
            let (px, pz) = HERO_SELECT_PEDESTAL;
            set_vec4(self.prop_shader, self.loc_p_tint, [1.0, 1.0, 1.0, 1.0]);
            set_vec4(self.prop_shader, self.loc_p_params, [*mat_class as f32, 1.0, target[0], target[2]]);
            unsafe {
                r::DrawModelEx(
                    *model,
                    r::Vector3 { x: px, y: terrain_y(px, pz), z: pz },
                    r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                    0.0,
                    r::Vector3 { x: 1.4, y: 1.35, z: 1.4 },
                    white,
                );
            }
        }

        // 2c. Walkable Hero + subtle tactical stealth ring
        unsafe {
            let ring_col = match sim.stealth {
                StealthState::HiddenInBush(_) => r::Color { r: 74, g: 242, b: 204, a: 230 },
                StealthState::RevealedInBush(_) => r::Color { r: 248, g: 176, b: 68, a: 230 },
                StealthState::Visible => r::Color { r: 24, g: 44, b: 42, a: 130 },
            };
            r::DrawCircle3D(
                r::Vector3 { x: hx, y: hy + 0.06, z: hz },
                hero.radius_m * 1.15,
                r::Vector3 { x: 1.0, y: 0.0, z: 0.0 },
                90.0,
                ring_col,
            );
        }
        set_vec4(
            self.prop_shader,
            self.loc_p_tint,
            [
                hero.primary_rgb[0] as f32 / 255.0 * 1.15,
                hero.primary_rgb[1] as f32 / 255.0 * 1.15,
                hero.primary_rgb[2] as f32 / 255.0 * 1.15,
                alpha,
            ],
        );
        set_vec4(self.prop_shader, self.loc_p_params, [0.0, 0.0, target[0], target[2]]);
        unsafe {
            r::DrawModelEx(
                self.hero_model,
                r::Vector3 { x: hx, y: hy, z: hz },
                r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                hyaw.to_degrees(),
                r::Vector3 { x: hero.height_m, y: hero.height_m, z: hero.height_m },
                white,
            );
        }

        // 2d. `element`-Grade 306 blades/m² Instanced Velvet Meadow + 22 Tall-Grass MOBA Stealth Bushes
        self.meadow.draw(&MeadowFrame {
            focus: target,
            cam_dist,
            hero_pos: [hx, hy, hz],
            time: sim.time,
            clear_hero_pedestal: sim.camera_mode == CameraMode::HeroSelectStage,
            light_vp,
            shadow_tex_id: self.rt_shadow.texture.id,
        });

        // 2e. Sunken Dota 2 River & Waterfall (Beer-Lambert transparent shore + 3 live styles via F6!)
        set_mat(self.water_shader, self.loc_w_light_vp, light_vp);
        bind_tex_slot(self.water_shader, self.loc_w_shadow, 1, self.rt_shadow.texture.id);
        set_f32(self.water_shader, self.loc_w_time, sim.time);
        set_vec4(
            self.water_shader,
            self.loc_w_focus,
            [target[0], sim.river_style.index(), target[2], 0.0],
        );
        unsafe {
            r::DrawModel(self.terrain.water_model, r::Vector3 { x: 0.0, y: 0.0, z: 0.0 }, 1.0, white);
            r::rlDrawRenderBatchActive();
            r::rlEnableBackfaceCulling();
            r::EndMode3D();
            r::EndTextureMode();
        }

        // ====================================================================
        // PASS 3: Fullscreen `vivid()` Gouache + Optional Subtle Wide-Angle Lens
        // ====================================================================
        let sw = unsafe { r::GetScreenWidth() };
        let sh = unsafe { r::GetScreenHeight() };
        let fps = unsafe { r::GetFPS() };
        let aspect = (self.rt_w as f32 / self.rt_h.max(1) as f32).max(0.5);
        let lens_k = if sim.lens_distortion && sim.camera_mode == CameraMode::MobaPlay {
            BARREL_K
        } else {
            0.0
        };
        let lens_fit = if lens_k > 0.0 {
            1.0 / (1.0 + lens_k * (aspect * aspect + 1.0))
        } else {
            1.0
        };

        unsafe {
            r::BeginDrawing();
            r::ClearBackground(r::Color { r: 16, g: 22, b: 24, a: 255 });
            r::rlDrawRenderBatchActive();
            r::rlDisableDepthTest();
            r::rlDisableBackfaceCulling();
            r::rlDisableColorBlend();

            r::rlEnableShader(self.post_shader.id);
            // Bind `rt_scene` on slot 1 so slot 0 stays completely clean for raylib's 2D HUD batcher!
            bind_tex_slot(self.post_shader, self.loc_post_scene, 1, self.rt_scene.texture.id);
            set_vec4(self.post_shader, self.loc_post_lens, [lens_k, lens_fit, aspect, 0.0]);
            r::rlEnableVertexArray(self.post_vao);
            r::rlDrawVertexArray(0, 3);
            r::rlDisableVertexArray();
            r::rlDisableShader();

            // Leave depth test DISABLED for crisp 2D HUD overlays!
            r::rlActiveTextureSlot(0);
            r::rlEnableColorBlend();
            r::rlEnableBackfaceCulling();
        }

        // ====================================================================
        // PASS 4: Crisp 2D Tactical HUD (always rectilinear, zero lens warp!)
        // ====================================================================
        hud::draw_hud(sim, sw, sh, fps);

        unsafe {
            r::EndDrawing();
        }
    }

    pub fn unload(self) {
        self.terrain.unload();
        drop(self.meadow);
        for (_, a) in self.assets {
            a.unload();
        }
        unsafe {
            r::UnloadModel(self.hero_model);
            r::rlUnloadVertexArray(self.post_vao);
            r::UnloadRenderTexture(self.rt_shadow);
            r::UnloadRenderTexture(self.rt_scene);
            r::UnloadTexture(self.tex_meadow);
            r::UnloadTexture(self.tex_stone);
            r::UnloadTexture(self.tex_cliff);
            r::UnloadTexture(self.tex_gold);
            r::UnloadShader(self.shadow_shader);
            r::UnloadShader(self.terrain_shader);
            r::UnloadShader(self.prop_shader);
            r::UnloadShader(self.water_shader);
            r::UnloadShader(self.post_shader);
        }
    }
}
