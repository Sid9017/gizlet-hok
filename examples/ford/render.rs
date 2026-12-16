use crate::geometry::*;
use crate::matchplay::*;
use crate::{hud, spells};
use r::{Camera3D, Color, Model, Texture2D, Vector2, Vector3};
use raylib_sys as r;
use std::path::Path;

pub const WHITE: Color = rgb(255, 255, 255);
pub const INK: Color = rgb(12, 13, 34);
pub const BLUE: Color = rgb(62, 227, 247);
pub const RED: Color = rgb(255, 89, 86);
pub const GOLD: Color = rgb(250, 202, 126);
pub const LILAC: Color = rgb(193, 137, 255);
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}
pub fn fade(c: Color, a: f32) -> Color {
    Color {
        a: (255. * a.clamp(0., 1.)) as u8,
        ..c
    }
}
pub fn team(n: usize) -> Color {
    if n == 0 { BLUE } else { RED }
}
pub fn v(p: P) -> Vector2 {
    Vector2 { x: p.0, y: p.1 }
}
pub fn rect(x: f32, y: f32, width: f32, height: f32) -> r::Rectangle {
    r::Rectangle {
        x,
        y,
        width,
        height,
    }
}
pub fn fill(p: P, w: f32, h: f32, tint: Color) {
    unsafe {
        r::DrawRectangleRec(rect(p.0, p.1, w, h), tint);
    }
}
pub fn line(a: P, b: P, w: f32, tint: Color) {
    unsafe {
        r::DrawLineEx(v(a), v(b), w, tint);
    }
}
pub fn polar(a: f32) -> P {
    P(a.cos(), a.sin())
}
pub fn flat(p: P) -> P {
    P(p.0, p.1 * 0.75)
}

pub struct Lens {
    pub center: P,
}
impl Lens {
    pub fn at(&self, p: P) -> P {
        P(320., 240.) + flat(p - self.center)
    }
    fn camera(&self) -> Camera3D {
        Camera3D {
            position: Vector3 {
                x: self.center.0,
                y: 600.,
                z: self.center.1 + 529.15,
            },
            target: Vector3 {
                x: self.center.0,
                y: 0.,
                z: self.center.1,
            },
            up: Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            fovy: 480.,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        }
    }
}

fn hero_scale(id: usize) -> f32 {
    if id == 0 { 32. } else { 29.5 }
}

pub struct Renderer {
    heroes: [Actor; 4],
    guard: Model,
    castle: Model,
    land: Model,
    pub faces: Texture2D,
    pub powers: Texture2D,
    pub icons: Texture2D,
    pub text: r::Font,
    pub numerals: r::Font,
    stage: r::RenderTexture2D,
    light: r::Shader,
    clock: i32,
}

fn river_shader() -> r::Shader {
    let shader = if unsafe { r::rlGetVersion() } == r::rlGlVersion::RL_OPENGL_ES_30 as i32 {
        "#version 300 es\nprecision highp float;\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    } else if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        "#version 100\nprecision highp float;\n#define SAMPLE texture2D\n#define OUTPUT gl_FragColor\nvarying vec4 fragColor;\nvarying vec2 fragTexCoord;\n"
    } else {
        "#version 330\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    };
    let fragment =
        std::ffi::CString::new(format!("{shader}{}", include_str!("water.glsl"))).unwrap();
    unsafe { r::LoadShaderFromMemory(std::ptr::null(), fragment.as_ptr()) }
}

impl Renderer {
    pub fn new(root: &Path) -> Self {
        let font = |name: &str, size, chars: &str| {
            let codes: Vec<i32> = chars.chars().map(|c| c as i32).collect();
            unsafe {
                let font = r::LoadFontEx(
                    filename(&root.join(name)).as_ptr(),
                    size,
                    codes.as_ptr(),
                    codes.len() as i32,
                );
                r::SetTextureFilter(
                    font.texture,
                    r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
                );
                font
            }
        };
        let light = river_shader();
        let land = load_model(&root.join("valley.glb"));
        let stage = unsafe { r::LoadRenderTexture(640, 480) };
        unsafe {
            assert!(light.id != r::rlGetShaderIdDefault(), "River shader failed");
            for i in 0..land.materialCount as usize {
                let material = &mut *land.materials.add(i);
                if (*material.maps).texture.id != r::rlGetTextureIdDefault() {
                    material.shader = light;
                }
            }
            r::SetTextureFilter(
                stage.texture,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
        }
        Self {
            heroes: ["lilac", "ember", "tide", "fern"]
                .map(|s| Actor::load(&root.join(format!("{s}.glb")))),
            guard: load_model(&root.join("guard.glb")),
            castle: load_model(&root.join("tower.glb")),
            land,
            faces: load_texture(&root.join("cast.png")),
            powers: load_texture(&root.join("powers.png")),
            icons: spells::light_atlas(),
            stage,
            light,
            clock: unsafe { r::GetShaderLocation(light, c"elapsed".as_ptr()) },
            numerals: font(
                "inter.ttf",
                34,
                "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZv .:/+-",
            ),
            text: font("zh.ttf", 34, include_str!("assets/letters.txt")),
        }
    }
    pub fn draw(&self, g: &Match, keyboard: bool, bare: bool) {
        let shake = P((g.time * 197.).sin(), (g.time * 156.).cos()) * (g.shake * 21.);
        let lens = Lens {
            center: g.camera + shake,
        };
        let cam = lens.camera();
        unsafe {
            r::BeginTextureMode(self.stage);
            r::ClearBackground(INK);
            r::BeginMode3D(cam);
            r::SetShaderValue(
                self.light,
                self.clock,
                (&g.time as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            draw_model(self.land, P::default(), 0., 0., 1., WHITE);
            r::EndMode3D();
        }
        if !bare && g.gallery {
            self.gallery(g, keyboard);
        } else if !bare {
            self.water(g, &lens);
            self.ground(g, &lens);
            spells::floor(self, g, &lens);
            unsafe {
                r::BeginMode3D(cam);
            }
            // When a unit is on the far side, let the unit draw through
            // the translucent tower without changing its solid footprint.
            let obscures = SITES.map(|site| {
                let behind = |p: P| {
                    let d = p - site;
                    d.0.abs() < 36. && (-98. ..0.).contains(&d.1)
                };
                g.units.iter().any(|u| u.hp > 0. && behind(u.pos))
                    || g.army.iter().any(|m| behind(m.pos))
            });
            for (i, site) in SITES.iter().enumerate() {
                if g.tower[i] <= 0. {
                    continue;
                }
                if obscures[i] {
                    unsafe {
                        r::rlDisableDepthMask();
                    }
                    draw_model(self.castle, *site, 0., 0., 25., fade(WHITE, 0.32));
                    unsafe {
                        r::rlEnableDepthMask();
                    }
                } else {
                    draw_model(self.castle, *site, 0., 0., 25., WHITE);
                }
            }
            for mob in &g.army {
                draw_model(
                    self.guard,
                    mob.pos,
                    1.,
                    if mob.team == 0 { 126. } else { -54. },
                    14.,
                    if mob.team == 0 {
                        rgb(105, 207, 255)
                    } else {
                        rgb(255, 113, 91)
                    },
                );
            }
            for (id, u) in g.units.iter().enumerate() {
                if u.hp <= 0. {
                    continue;
                }
                let angle = 90. - u.face.1.atan2(u.face.0).to_degrees();
                let pose = if u.attack > 0. {
                    49. + 11.9 * (1. - u.attack / 0.39)
                } else if u.walking {
                    32. + u.stride * 16.
                } else {
                    1. + (g.time * 21. + id as f32 * 7.) % 30.
                };
                let tint = if u.flash > 0. {
                    rgb(255, 189, 196)
                } else {
                    WHITE
                };
                self.heroes[id].draw(u.pos, angle, hero_scale(id), pose, tint);
            }
            unsafe {
                r::EndMode3D();
            }
            for (i, site) in SITES.iter().enumerate() {
                if g.tower[i] > 0. && !obscures[i] {
                    self.crystal(lens.at(*site) - P(0., 52.), i, g.time);
                }
            }
            spells::above(self, g, &lens);
            hud::draw(self, g, &lens, keyboard);
        }
        unsafe {
            r::EndTextureMode();
            let (w, h) = (r::GetScreenWidth() as f32, r::GetScreenHeight() as f32);
            let scale = (w / 640.).min(h / 480.);
            r::BeginDrawing();
            r::ClearBackground(INK);
            r::DrawTexturePro(
                self.stage.texture,
                rect(0., 0., 640., -480.),
                rect(
                    (w - 640. * scale) * 0.5,
                    (h - 480. * scale) * 0.5,
                    640. * scale,
                    480. * scale,
                ),
                v(P::default()),
                0.,
                WHITE,
            );
            r::EndDrawing();
        }
    }

    fn gallery(&self, g: &Match, keyboard: bool) {
        fill(P(0., 0.), 640., 480., fade(INK, 0.86));
        let i = g.chosen;
        let light = [LILAC, RED, BLUE, GOLD][i];
        self.bloom(P(308., 222.), 264., fade(light, 0.26));
        let view = Camera3D {
            position: Vector3 {
                x: 0.,
                y: 1.68,
                z: 7.,
            },
            target: Vector3 {
                x: 0.,
                y: 0.98,
                z: 0.,
            },
            up: Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            fovy: 2.77,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        };
        self.shadow(P(308., 407.), 99.);
        for r in [118., 122., 129.] {
            self.patch(1, P(308., 407.), P(2.17, 0.45) * r, 0., fade(GOLD, 0.73));
        }
        let frame = if g.pose > 0. {
            49. + (1. - g.pose) * 11.9
        } else {
            1. + (g.inspect_time * 20.) % 30.
        };
        unsafe {
            r::BeginMode3D(view);
        }
        self.heroes[i].draw(
            P(-0.07, 0.),
            -9. + g.yaw + 10. * (g.inspect_time * 1.33).sin(),
            1.,
            frame,
            WHITE,
        );
        unsafe {
            r::EndMode3D();
        }
        hud::gallery(self, g, keyboard);
    }
    fn water(&self, g: &Match, lens: &Lens) {
        for lamp in [P(-263., -59.), P(81., -261.), P(67., 322.)] {
            let p = lens.at(lamp);
            self.bloom(p, 29., fade(rgb(255, 155, 55), 0.47));
            self.star(p, 13. + (g.time * 3.).sin() * 1.3, GOLD);
        }
        for i in 0..39 {
            let phase = i as f32 * 13.871;
            let t = g.time * 0.8 + phase;
            let p = P(phase.cos(), phase.sin()) * (41. + 28. * (3. * phase).sin())
                + P(0.76, 0.64) * ((i * 127 % 690) as f32 - 345.);
            let opacity = (t * 2.5).cos().max(0.);
            if opacity > 0.07 {
                self.star(
                    lens.at(p + P(t.sin() * 3., t.cos())),
                    1.5 + opacity * 4.8,
                    fade(rgb(190, 241, 255), opacity * 0.91),
                );
            }
        }
        for (index, u) in g.units.iter().enumerate() {
            if u.hp > 0. && u.pos.dot(P(0.66, -0.75)).abs() < 75. {
                for k in 0..2 {
                    let f = (g.time * 1.14 + k as f32 * 0.5 + index as f32 * 0.26).fract();
                    self.halo(
                        lens.at(u.pos - u.face * if u.walking { f * 31. } else { 0. }),
                        11. + f * 24.,
                        fade(rgb(170, 231, 251), (1. - f) * 0.50),
                    );
                }
            }
        }
    }

    fn ground(&self, g: &Match, lens: &Lens) {
        for (i, base) in SITES.iter().enumerate() {
            let p = lens.at(*base);
            self.shadow(p, 46.);
            self.halo(p, 32., fade(team(i), 0.86));
        }
        for m in &g.army {
            self.shadow(lens.at(m.pos), 10.);
        }
        for (id, u) in g.units.iter().enumerate() {
            if u.hp <= 0. {
                continue;
            }
            let p = lens.at(u.pos);
            self.shadow(p, 20.);
            self.halo(p, 17., fade(team(side(id)), 0.93));
            if id == 0 {
                self.halo(p, 20., fade(BLUE, 0.98));
                self.star(p + P(0., 14.4), 10., WHITE);
            }
        }
    }

    fn crystal(&self, at: P, side: usize, t: f32) {
        let p = at + P(0., (t * 2.).sin() * 1.5);
        let color = if side == 0 {
            rgb(42, 155, 255)
        } else {
            rgb(255, 55, 61)
        };
        self.bloom(p, 39., fade(color, 0.74));
        let top = p - P(0., 20.);
        let bottom = p + P(0., 13.);
        let points = [p - P(11., 2.), p + P(-2., 3.), p + P(10., -2.)];
        triangle(top, points[0], points[1], color);
        triangle(
            top,
            points[1],
            points[2],
            if side == 0 {
                rgb(95, 248, 255)
            } else {
                rgb(255, 162, 91)
            },
        );
        triangle(
            bottom,
            points[1],
            points[0],
            if side == 0 {
                rgb(56, 80, 204)
            } else {
                rgb(165, 35, 77)
            },
        );
        triangle(bottom, points[2], points[1], color);
        self.star(points[1], 20., WHITE);
    }

    // Check the animated vertices from the same GLBs and animation frames
    // used in combat. Catch changes to poses that outgrow collision discs.
    #[cfg(target_os = "macos")]
    pub fn inspect_clearance(&self) {
        for (id, actor) in self.heroes.iter().enumerate() {
            let mut radius = 0.0_f32;
            for frame in 0..=153 {
                unsafe {
                    r::BeginTextureMode(self.stage);
                    r::BeginMode3D(
                        Lens {
                            center: P::default(),
                        }
                        .camera(),
                    );
                    actor.draw(P::default(), 0., 1., frame as f32 / 2.5, WHITE);
                    r::EndMode3D();
                    r::EndTextureMode();
                    for index in 0..actor.model.meshCount {
                        let mesh = *actor.model.meshes.add(index as usize);
                        let vertices = std::slice::from_raw_parts(
                            mesh.animVertices,
                            mesh.vertexCount as usize * 3,
                        );
                        for p in vertices.as_chunks::<3>().0 {
                            radius = radius.max(p[0].hypot(p[2]));
                        }
                    }
                }
            }
            let extent = radius * hero_scale(id);
            println!("Hero {id} animated radius {extent}");
            assert!(
                extent > 0. && extent <= crate::terrain::HERO,
                "hero {id} exceeds collision radius"
            );
        }
    }
    #[cfg(target_os = "macos")]
    pub fn capture(&self, path: &Path) {
        unsafe {
            let mut image = r::LoadImageFromTexture(self.stage.texture);
            r::ImageFlipVertical(&mut image);
            assert!(r::ExportImage(image, filename(path).as_ptr()));
            r::UnloadImage(image);
        }
    }
}
fn triangle(a: P, b: P, c: P, color: Color) {
    unsafe {
        r::DrawTriangle(v(a), v(b), v(c), color);
    }
}
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for model in [self.land, self.guard, self.castle] {
                release_model(model);
            }
            for tex in [self.faces, self.icons, self.powers] {
                r::UnloadTexture(tex);
            }
            r::UnloadFont(self.text);
            r::UnloadFont(self.numerals);
            r::UnloadRenderTexture(self.stage);
            r::UnloadShader(self.light);
        }
    }
}
