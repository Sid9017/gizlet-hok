//! Pure-Matte Storybook Gouache 3D Renderer for Emerald Gorge Milestone 1.

pub mod glb;
pub mod hud;
pub mod shaders;
pub mod standins;
pub mod terrain;

use crate::render::glb::{load_glb_file, upload_raw_mesh};
use crate::render::shaders::{
    GRASS_FS, GRASS_VS, PROP_FS, PROP_VS, TERRAIN_FS, TERRAIN_VS, WATER_FS, WATER_VS,
    compile_shader,
};
use crate::render::standins::{StandinModel, build_hero_standin, build_standin};
use crate::render::terrain::TerrainGeometry;
use raylib_sys as r;
use riftwatch::sim::{CameraMode, StealthState, WorldSim};
use riftwatch::world_spec::{AssetKind, HERO_SELECT_PEDESTAL, terrain_y};
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::Path;

pub const DEFAULT_WIDTH: i32 = 1280;
pub const DEFAULT_HEIGHT: i32 = 720;

enum LoadedAsset {
    TripoGlb {
        model: r::Model,
        texture: r::Texture2D,
        mat_class: i32,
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
    terrain_shader: r::Shader,
    prop_shader: r::Shader,
    water_shader: r::Shader,
    grass_shader: r::Shader,

    tex_meadow: r::Texture2D,
    tex_stone: r::Texture2D,
    tex_cliff: r::Texture2D,
    tex_gold: r::Texture2D,

    terrain: TerrainGeometry,
    assets: HashMap<AssetKind, LoadedAsset>,
    hero_model: r::Model,

    // Cached uniform locations
    loc_t_stone: i32,
    loc_t_cliff: i32,
    loc_t_gold: i32,
    loc_t_cam: i32,
    loc_t_focus: i32,

    loc_p_tint: i32,
    loc_p_params: i32,

    loc_w_time: i32,
    loc_w_focus: i32,

    loc_g_time: i32,
    loc_g_hero: i32,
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

impl Renderer {
    pub fn new(asset_root: &Path) -> Self {
        let terrain_shader = compile_shader(TERRAIN_VS, TERRAIN_FS);
        let prop_shader = compile_shader(PROP_VS, PROP_FS);
        let water_shader = compile_shader(WATER_VS, WATER_FS);
        let grass_shader = compile_shader(GRASS_VS, GRASS_FS);

        let tex_dir = asset_root.join("textures");
        let tex_meadow = load_tex(&tex_dir.join("tex_meadow_gouache.png"), true);
        let tex_stone = load_tex(&tex_dir.join("tex_stone_moss_gouache.png"), true);
        let tex_cliff = load_tex(&tex_dir.join("tex_cliff_strata_gouache.png"), true);
        let tex_gold = load_tex(&tex_dir.join("tex_alpine_gold_gouache.png"), true);

        let terrain = TerrainGeometry::build(terrain_shader, water_shader, grass_shader);
        // Attach tex_meadow onto slot 0 (MATERIAL_MAP_ALBEDO) of every terrain chunk
        for m in &terrain.ground_chunks {
            unsafe {
                (*(*m.materials).maps).texture = tex_meadow;
            }
        }

        // Load all 31 reused element Tripo GLBs + 21 Milestone 1 custom slots (GLB if present, else matte stand-in)
        let props_dir = asset_root.join("scene/props");
        let mut assets = HashMap::new();
        let all_kinds = [
            AssetKind::Elem01DolmenArch,
            AssetKind::Elem02LanternCairn,
            AssetKind::Elem03LanternShrine,
            AssetKind::Elem06CliffTree,
            AssetKind::Elem07MossyBoulder,
            AssetKind::Elem08DewBasin,
            AssetKind::Elem09StandingMonolith,
            AssetKind::Elem10FlagstoneSlab,
            AssetKind::Elem11RiverPebbles,
            AssetKind::Elem13CrackedSlab,
            AssetKind::Elem16GrassTuft,
            AssetKind::Elem17Wildflower,
            AssetKind::Elem18FernBush,
            AssetKind::Elem19LilyPad,
            AssetKind::Elem21MossVines,
            AssetKind::Elem23EarthCliff,
            AssetKind::Elem24WetFissure,
            AssetKind::Elem25CanopyTree,
            AssetKind::Elem27Waterwheel,
            AssetKind::Elem27WaterwheelForks,
            AssetKind::Elem40DryStoneStair,
            AssetKind::Elem41AlpinePine,
            AssetKind::Elem42CliffButtress,
            AssetKind::Elem43MossyLog,
            AssetKind::Elem44TimberBridge,
            AssetKind::Elem50CattailReeds,
            AssetKind::Elem53Silvergrass,
            AssetKind::Elem54CurvedWall,
            AssetKind::Elem55HedgeShrub,
            AssetKind::Elem56ChimePad,
            AssetKind::Elem63TrailStump,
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
                assets.insert(
                    kind,
                    LoadedAsset::TripoGlb {
                        model,
                        texture,
                        mat_class: kind.mat_class(),
                    },
                );
            } else {
                assets.insert(kind, LoadedAsset::Standin(Box::new(build_standin(kind, prop_shader))));
            }
        }

        let hero_model = build_hero_standin(prop_shader);

        Self {
            loc_t_stone: loc(terrain_shader, c"uTexStone"),
            loc_t_cliff: loc(terrain_shader, c"uTexCliff"),
            loc_t_gold: loc(terrain_shader, c"uTexGold"),
            loc_t_cam: loc(terrain_shader, c"uCamPos"),
            loc_t_focus: loc(terrain_shader, c"uFocus"),
            loc_p_tint: loc(prop_shader, c"uTint"),
            loc_p_params: loc(prop_shader, c"uParams"),
            loc_w_time: loc(water_shader, c"uTime"),
            loc_w_focus: loc(water_shader, c"uFocus"),
            loc_g_time: loc(grass_shader, c"uTime"),
            loc_g_hero: loc(grass_shader, c"uHeroPos"),
            terrain_shader,
            prop_shader,
            water_shader,
            grass_shader,
            tex_meadow,
            tex_stone,
            tex_cliff,
            tex_gold,
            terrain,
            assets,
            hero_model,
        }
    }

    pub fn draw(&self, sim: &WorldSim) {
        let (eye, target, fovy) = sim.camera_pose();
        let cam = r::Camera3D {
            position: r::Vector3 {
                x: eye[0],
                y: eye[1],
                z: eye[2],
            },
            target: r::Vector3 {
                x: target[0],
                y: target[1],
                z: target[2],
            },
            up: r::Vector3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            fovy,
            projection: r::CameraProjection::CAMERA_PERSPECTIVE as i32,
        };

        let sw = unsafe { r::GetScreenWidth() };
        let sh = unsafe { r::GetScreenHeight() };
        let fps = unsafe { r::GetFPS() };

        unsafe {
            r::BeginDrawing();
            // Clear storybook alpine daylight horizon sky
            r::ClearBackground(r::Color {
                r: 162,
                g: 206,
                b: 210,
                a: 255,
            });
            r::BeginMode3D(cam);
        }

        // 1. Terrain (pure matte gouache SW Nature vs NE Steam-Forge)
        set_vec4(self.terrain_shader, self.loc_t_cam, [eye[0], eye[1], eye[2], sim.time]);
        set_vec4(self.terrain_shader, self.loc_t_focus, [target[0], target[1], target[2], 0.0]);
        bind_tex_slot(self.terrain_shader, self.loc_t_stone, 1, self.tex_stone.id);
        bind_tex_slot(self.terrain_shader, self.loc_t_cliff, 2, self.tex_cliff.id);
        bind_tex_slot(self.terrain_shader, self.loc_t_gold, 3, self.tex_gold.id);
        for chunk in &self.terrain.ground_chunks {
            unsafe {
                r::DrawModel(
                    *chunk,
                    r::Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                    1.0,
                    r::Color { r: 255, g: 255, b: 255, a: 255 },
                );
            }
        }

        // 2. Props & Buildings (31 real element Tripo GLBs + 21 Milestone 1 stand-ins)
        let white = r::Color { r: 255, g: 255, b: 255, a: 255 };
        for p in &sim.props {
            let Some(asset) = self.assets.get(&p.kind) else {
                continue;
            };
            let pos = r::Vector3 { x: p.x, y: p.y, z: p.z };
            let scale = r::Vector3 {
                x: p.scale[0],
                y: p.scale[1],
                z: p.scale[2],
            };
            let deg = p.yaw.to_degrees();
            match asset {
                LoadedAsset::TripoGlb { model, mat_class, .. } => {
                    set_vec4(self.prop_shader, self.loc_p_tint, [p.tint[0], p.tint[1], p.tint[2], 1.0]);
                    set_vec4(self.prop_shader, self.loc_p_params, [*mat_class as f32, 1.0, target[0], target[2]]);
                    if p.spin_speed.abs() > 0.01 {
                        // Waterwheel rotates around its local Z axis at hub origin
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
                        r::DrawModelEx(
                            st.body,
                            pos,
                            r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                            deg,
                            scale,
                            white,
                        );
                    }
                    if let Some(em) = st.emissive {
                        set_vec4(self.prop_shader, self.loc_p_params, [3.0, 0.0, target[0], target[2]]);
                        unsafe {
                            r::DrawModelEx(
                                em,
                                pos,
                                r::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                                deg,
                                scale,
                                white,
                            );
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

        // 3. Walkable Hero (or Hero on 3D Hero Select Pedestal!)
        let hero = sim.hero();
        let (hx, hy, hz, hyaw, alpha) = if sim.camera_mode == CameraMode::HeroSelectStage {
            let (px, pz) = HERO_SELECT_PEDESTAL;
            // Face the southwest camera cleanly with gentle turntable motion
            (px, terrain_y(px, pz) + 0.36, pz, -std::f32::consts::FRAC_PI_4 * 3.0 + (sim.time * 0.45).sin() * 0.25, 1.0)
        } else {
            let a = match sim.stealth {
                StealthState::HiddenInBush(_) => 0.56,
                _ => 1.0,
            };
            let stride_bob = if sim.current_speed > 0.2 {
                (sim.stride_phase * std::f32::consts::TAU * 2.0).sin().abs() * 0.09
            } else {
                0.0
            };
            (sim.hero_pos.x, sim.hero_y + stride_bob, sim.hero_pos.z, sim.hero_yaw, a)
        };

        // Ground shadow / stealth indicator ring under hero
        unsafe {
            let ring_col = match sim.stealth {
                StealthState::HiddenInBush(_) => r::Color { r: 74, g: 242, b: 204, a: 220 },
                StealthState::RevealedInBush(_) => r::Color { r: 248, g: 176, b: 68, a: 220 },
                StealthState::Visible => r::Color { r: 24, g: 44, b: 42, a: 140 },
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
                r::Vector3 {
                    x: hero.height_m,
                    y: hero.height_m,
                    z: hero.height_m,
                },
                white,
            );
        }

        // 4. Wind-Swaying Ordinary Meadow + 22 Tall-Grass MOBA Stealth Bushes (real hero-foot parting!)
        set_f32(self.grass_shader, self.loc_g_time, sim.time);
        set_vec4(self.grass_shader, self.loc_g_hero, [hx, hy, hz, 1.55]);
        for batch in &self.terrain.grass_batches {
            unsafe {
                r::DrawModel(*batch, r::Vector3 { x: 0.0, y: 0.0, z: 0.0 }, 1.0, white);
            }
        }

        // 5. Central Jade River & SW Blue Waterfall (transparent caustic water + white shoreline foam)
        set_f32(self.water_shader, self.loc_w_time, sim.time);
        set_vec4(self.water_shader, self.loc_w_focus, [target[0], target[1], target[2], 0.0]);
        unsafe {
            r::DrawModel(self.terrain.water_model, r::Vector3 { x: 0.0, y: 0.0, z: 0.0 }, 1.0, white);
            r::EndMode3D();
        }

        // 6. 2D HUD Overlay
        hud::draw_hud(sim, sw, sh, fps);

        unsafe {
            r::EndDrawing();
        }
    }

    pub fn unload(self) {
        self.terrain.unload();
        for (_, a) in self.assets {
            a.unload();
        }
        unsafe {
            r::UnloadModel(self.hero_model);
            r::UnloadTexture(self.tex_meadow);
            r::UnloadTexture(self.tex_stone);
            r::UnloadTexture(self.tex_cliff);
            r::UnloadTexture(self.tex_gold);
            r::UnloadShader(self.terrain_shader);
            r::UnloadShader(self.prop_shader);
            r::UnloadShader(self.water_shader);
            r::UnloadShader(self.grass_shader);
        }
    }
}
