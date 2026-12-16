use crate::geometry::*;
use crate::matchplay::*;
use crate::nature::{Foliage, water};
use crate::{hud, spells};
use r::{Camera3D, Color, Model, Texture2D, Vector2, Vector3};
use raylib_sys as r;
use std::path::Path;

pub const CREAM: Color = rgb(255, 247, 218);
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
    [34., 32., 32., 31.][id]
}

pub struct Renderer {
    heroes: [Actor; 4],
    field: [Actor; 4],
    guard: Model,
    castle: Model,
    land: Model,
    pub portraits: r::RenderTexture2D,
    scene: r::RenderTexture2D,
    edges: r::Shader,
    frost: Frost,
    pub powers: Texture2D,
    pub icons: Texture2D,
    pub text: r::Font,
    pub numerals: r::Font,
    stage: r::RenderTexture2D,
    terrain: r::Shader,
    shade: i32,
    light: r::Shader,
    clock: i32,
    stream: Model,
    canopy: Foliage,
    grass: Foliage,
}

fn shader(program: &str) -> r::Shader {
    let shader = if unsafe { r::rlGetVersion() } == r::rlGlVersion::RL_OPENGL_ES_30 as i32 {
        "#version 300 es\nprecision highp float;\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    } else if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        "#version 100\nprecision highp float;\n#define SAMPLE texture2D\n#define OUTPUT gl_FragColor\nvarying vec4 fragColor;\nvarying vec2 fragTexCoord;\n"
    } else {
        "#version 330\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    };
    let fragment = std::ffi::CString::new(format!("{shader}{}", program)).unwrap();
    unsafe { r::LoadShaderFromMemory(std::ptr::null(), fragment.as_ptr()) }
}

// Read only the scene attachment. Compositing the glass on the separate
// HUD target keeps glyphs and portraits sharp, even on overlapping panels.
struct Frost {
    down: r::Shader,
    step: i32,
    glass: r::Shader,
    bounds: i32,
    levels: [r::RenderTexture2D; 2],
}
impl Frost {
    fn new() -> Self {
        let down = shader(include_str!("frost.glsl"));
        let glass = shader(include_str!("glass.glsl"));
        unsafe {
            for s in [down, glass] {
                assert_ne!(s.id, r::rlGetShaderIdDefault(), "Glass shader failed");
            }
            let levels = [r::LoadRenderTexture(160, 120), r::LoadRenderTexture(80, 60)];
            for level in levels {
                assert!(r::IsRenderTextureValid(level));
                r::SetTextureFilter(
                    level.texture,
                    r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
                );
                r::SetTextureWrap(level.texture, r::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            }
            Self {
                down,
                glass,
                levels,
                step: r::GetShaderLocation(down, c"stepUV".as_ptr()),
                bounds: r::GetShaderLocation(glass, c"panel".as_ptr()),
            }
        }
    }
    fn prepare(&self, mut input: Texture2D) {
        for level in self.levels {
            let step = [1. / input.width as f32, 1. / input.height as f32];
            unsafe {
                r::BeginTextureMode(level);
                r::BeginShaderMode(self.down);
                r::SetShaderValue(
                    self.down,
                    self.step,
                    step.as_ptr().cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_VEC2 as i32,
                );
                r::DrawTexturePro(
                    input,
                    rect(0., 0., input.width as f32, -(input.height as f32)),
                    rect(
                        0.,
                        0.,
                        level.texture.width as f32,
                        level.texture.height as f32,
                    ),
                    v(P::default()),
                    0.,
                    WHITE,
                );
                r::EndShaderMode();
                r::EndTextureMode();
            }
            input = level.texture;
        }
    }
}
impl Drop for Frost {
    fn drop(&mut self) {
        unsafe {
            for target in self.levels {
                r::UnloadRenderTexture(target);
            }
            r::UnloadShader(self.down);
            r::UnloadShader(self.glass);
        }
    }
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
        let edges = shader(include_str!("edges.glsl"));
        let scene = unsafe { r::LoadRenderTexture(640, 480) };
        let terrain = shader(include_str!("terrain.glsl"));
        let light = shader(include_str!("water.glsl"));
        let stream = load_model(&root.join("stream.glb"));
        let land = load_model(&root.join("valley.glb"));
        let stage = unsafe { r::LoadRenderTexture(640, 480) };
        unsafe {
            assert!(edges.id != r::rlGetShaderIdDefault(), "Edge shader failed");
            r::SetTextureFilter(
                scene.texture,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
            assert!(light.id != r::rlGetShaderIdDefault(), "River shader failed");
            assert_ne!(terrain.id, r::rlGetShaderIdDefault());
            for i in 0..land.materialCount as usize {
                (*land.materials.add(i)).shader = terrain;
            }
            for i in 0..stream.materialCount as usize {
                (*stream.materials.add(i)).shader = light;
            }
            r::SetTextureFilter(
                stage.texture,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
        }
        let mut renderer = Self {
            edges,
            frost: Frost::new(),
            scene,
            field: ["lilac", "ember", "tide", "fern"]
                .map(|s| Actor::load(&root.join(format!("{s}-field.glb")))),
            heroes: ["lilac", "ember", "tide", "fern"]
                .map(|s| Actor::load(&root.join(format!("{s}.glb")))),
            guard: load_model(&root.join("guard.glb")),
            castle: load_model(&root.join("tower.glb")),
            land,
            portraits: unsafe { r::LoadRenderTexture(512, 512) },
            powers: spells::seals(&root.join("abilities.png")),
            icons: spells::light_atlas(),
            stage,
            terrain,
            shade: unsafe { r::GetShaderLocation(terrain, c"elapsed".as_ptr()) },
            light,
            stream,
            canopy: Foliage::load(&root.join("boughs.glb")),
            grass: Foliage::load(&root.join("rushes.glb")),
            clock: unsafe { r::GetShaderLocation(light, c"elapsed".as_ptr()) },
            numerals: font(
                "inter.ttf",
                34,
                "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZv .:/+-",
            ),
            text: font("zh.ttf", 40, include_str!("assets/letters.txt")),
        };
        renderer.make_portraits();
        renderer
    }
    fn make_portraits(&mut self) {
        unsafe {
            r::BeginTextureMode(self.portraits);
            r::ClearBackground(r::Color {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            });
            let view = Camera3D {
                position: Vector3 {
                    x: 0.,
                    y: 0.,
                    z: 7.,
                },
                target: Vector3 {
                    x: 0.,
                    y: 0.,
                    z: 0.,
                },
                up: Vector3 {
                    x: 0.,
                    y: 1.,
                    z: 0.,
                },
                fovy: 3.24,
                projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
            };
            for (i, hero) in self.heroes.iter().enumerate() {
                let x = if i % 2 == 0 { -0.81 } else { 0.81 };
                let y = if i < 2 { 0.81 } else { -0.81 };
                r::BeginScissorMode((i % 2) as i32 * 256, (i / 2) as i32 * 256, 256, 256);
                r::BeginMode3D(view);
                hero.draw_at(P(x, 0.), y - 1.385, -8., 0.9, 1., WHITE);
                r::EndMode3D();
                r::EndScissorMode();
            }
            r::EndTextureMode();
            r::GenTextureMipmaps(&mut self.portraits.texture);
            r::SetTextureFilter(
                self.portraits.texture,
                r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32,
            );
        }
    }
    pub fn panel(&self, x: i32, y: i32, w: i32, h: i32) {
        let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
        let target = self.frost.levels[1].texture;
        let sx = target.width as f32 / 640.;
        let sy = target.height as f32 / 480.;
        let bounds = [x + w * 0.5, 480. - y - h * 0.5, w, h];
        unsafe {
            r::BeginShaderMode(self.frost.glass);
            r::SetShaderValue(
                self.frost.glass,
                self.frost.bounds,
                bounds.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
            );
            r::DrawTexturePro(
                target,
                rect(x * sx, (480. - y - h) * sy, w * sx, -h * sy),
                rect(x, y, w, h),
                v(P::default()),
                0.,
                WHITE,
            );
            r::EndShaderMode();
        }
    }
    pub fn draw(&self, g: &Match, keyboard: bool, bare: bool) {
        let impulse = 0.105 - g.shake;
        let shake = P((impulse * 104. + 1.8).sin(), (impulse * 91.).cos() * 0.64) * (g.shake * 32.);
        let lens = Lens {
            center: g.camera + shake,
        };
        let cam = lens.camera();
        unsafe {
            r::BeginTextureMode(self.scene);
            r::ClearBackground(INK);
            r::BeginMode3D(cam);
            r::SetShaderValue(
                self.light,
                self.clock,
                (&g.time as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            r::SetShaderValue(
                self.terrain,
                self.shade,
                (&g.time as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            draw_model(self.land, P::default(), 0., 0., 1., WHITE);
            draw_model(self.stream, P::default(), 0., 0., 1., WHITE);
            self.canopy.draw(&g.habitat);
            self.grass.draw(&g.habitat);
            r::EndMode3D();
        }
        if !bare && g.gallery {
            self.gallery(g);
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
                    draw_model(self.castle, *site, 0., 0., 22., fade(WHITE, 0.32));
                    unsafe {
                        r::rlEnableDepthMask();
                    }
                } else {
                    draw_model(self.castle, *site, 0., 0., 22., WHITE);
                }
            }
            for mob in &g.army {
                draw_model(
                    self.guard,
                    mob.pos,
                    if water(mob.pos) { -2. } else { 0. },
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
                let lift = if u.recoil.len() > 1. {
                    4. * (u.flash * 20.94).sin().max(0.)
                } else {
                    0.
                };
                self.field[id].draw_at(
                    u.pos,
                    lift - if water(u.pos) { 3.5 } else { 0. },
                    angle,
                    hero_scale(id),
                    pose,
                    tint,
                );
            }
            unsafe {
                r::EndMode3D();
            }
            for (i, site) in SITES.iter().enumerate() {
                if g.tower[i] > 0. && !obscures[i] {
                    self.crystal(lens.at(*site) - P(0., 54.), i, g.time);
                }
            }
            for w in &g.habitat.ripples {
                let at = lens.at(w.at);
                let f = w.age / 0.65;
                if f < 0.5 {
                    for j in 0..5 {
                        let ray = polar(j as f32 * 2.4 + w.at.0);
                        let p = at + flat(ray * (10. + f * 35.) - w.axis * (f * 38.)) * w.size
                            - P(0., w.size * f * (119. - 239. * f));
                        self.patch(
                            4,
                            p,
                            P(4., 7.) * ((1. - 2. * f) * w.size),
                            ray.0 * 32.,
                            fade(CREAM, 0.88),
                        );
                    }
                }
            }
            spells::above(self, g, &lens);
        }
        if !bare {
            self.petals(g.time + g.inspect_time);
        }
        unsafe {
            r::EndTextureMode();
            if !bare {
                self.frost.prepare(self.scene.texture);
            }
            r::BeginTextureMode(self.stage);
            r::ClearBackground(INK);
            r::BeginShaderMode(self.edges);
            r::DrawTextureRec(
                self.scene.texture,
                rect(0., 0., 640., -480.),
                v(P::default()),
                WHITE,
            );
            r::EndShaderMode();
        }
        if !bare && g.gallery {
            hud::gallery(self, g, keyboard);
        } else if !bare {
            hud::draw(self, g, &lens, keyboard);
        }
        unsafe {
            r::EndTextureMode();
            #[cfg(target_os = "macos")]
            if !r::IsWindowReady() {
                return;
            }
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

    fn gallery(&self, g: &Match) {
        fill(P(0., 0.), 640., 480., fade(rgb(17, 50, 51), 0.39));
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
                y: 1.126,
                z: 0.,
            },
            up: Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            fovy: 2.96,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        };
        self.shadow(P(308., 407.), 99.);
        self.patch(1, P(308., 407.), P(226., 49.), 0., fade(CREAM, 0.54));
        let frame = if g.pose > 0. {
            49. + (1. - g.pose) * 11.9
        } else {
            1. + (g.inspect_time * 20.) % 30.
        };
        unsafe {
            r::BeginMode3D(view);
        }
        self.heroes[i].draw(
            P(-0.117, 0.),
            -9. + g.yaw + 10. * (g.inspect_time * 1.33).sin(),
            1.,
            frame,
            WHITE,
        );
        unsafe {
            r::EndMode3D();
        }
    }
    fn water(&self, g: &Match, lens: &Lens) {
        for lamp in [P(-249., 12.), P(65., -224.), P(268., 50.), P(-117., 264.)] {
            let p = lens.at(lamp) - P(0., 26.);
            self.bloom(p, 29., fade(rgb(255, 155, 55), 0.47));
            self.star(p, 13. + (g.time * 3.).sin() * 1.3, GOLD);
        }
        for i in 0..22 {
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
        for w in &g.habitat.ripples {
            let f = w.age / 0.65;
            let p = lens.at(w.at);
            self.halo(
                p,
                w.size * (10. + 28. * f),
                fade(rgb(213, 255, 249), 0.95 * (1. - f)),
            );
            self.halo(
                p,
                w.size * (7. + 19. * f),
                fade(rgb(221, 255, 252), 0.59 * (1. - f)),
            );
        }
    }

    fn petals(&self, time: f32) {
        for i in 0..26 {
            let f = i as f32;
            let t = time * (0.72 + (f * 4.39).cos() * 0.25);
            let p = P(
                (f * 317. + t * 37. + 9. * (f + t * 1.3).sin()).rem_euclid(680.) - 20.,
                (f * 161. + t * 17. + 12. * (f + t * 1.95).cos()).rem_euclid(516.) - 18.,
            );
            let w = if i % 6 == 0 { 8. } else { 4.6 };
            self.patch(
                4,
                p,
                P(w, 1. + w * 0.5 * (t * 2.8 + f).cos().abs()),
                f * 34. + t * 86.,
                fade(rgb(255, 202, 209), 0.85),
            );
        }
    }
    fn ground(&self, g: &Match, lens: &Lens) {
        for (i, base) in SITES.iter().enumerate() {
            let p = lens.at(*base);
            self.shadow(p, 36.);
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
        let c = team(side);
        let p = at - P(0., 5. + 1.6 * (t * 2.5).sin());
        self.bloom(p, 24., fade(c, 0.65));
        self.disc(p, 7., c);
        self.star(p, 14., WHITE);
    }
    // Check the animated vertices from the same GLBs and animation frames
    // used in combat. Catch changes to poses that outgrow collision discs.
    #[cfg(target_os = "macos")]
    pub fn inspect_clearance(&self) {
        for (id, actor) in self.field.iter().enumerate() {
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
    pub fn icon_export(&self, path: &Path) {
        unsafe {
            let dst = r::LoadRenderTexture(512, 512);
            r::BeginTextureMode(dst);
            r::ClearBackground(rgb(30, 103, 110));
            self.disc(P(256., 260.), 229., rgb(255, 218, 129));
            self.bloom(P(191., 133.), 198., CREAM);
            r::BeginMode3D(Camera3D {
                position: Vector3 {
                    x: 0.,
                    y: 1.6,
                    z: 7.,
                },
                target: Vector3 {
                    x: 0.,
                    y: 1.48,
                    z: 0.,
                },
                up: Vector3 {
                    x: 0.,
                    y: 1.,
                    z: 0.,
                },
                fovy: 1.82,
                projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
            });
            self.heroes[0].draw(P(0., 0.), -12., 1., 2., WHITE);
            r::EndMode3D();
            r::EndTextureMode();
            let mut image = r::LoadImageFromTexture(dst.texture);
            r::ImageFlipVertical(&mut image);
            assert!(r::ExportImage(image, filename(path).as_ptr()));
            r::UnloadImage(image);
            r::UnloadRenderTexture(dst);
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
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for model in [self.land, self.guard, self.castle, self.stream] {
                release_model(model);
            }
            r::UnloadShader(self.edges);
            r::UnloadRenderTexture(self.scene);
            r::UnloadRenderTexture(self.portraits);
            for tex in [self.icons, self.powers] {
                r::UnloadTexture(tex);
            }
            r::UnloadFont(self.text);
            r::UnloadFont(self.numerals);
            r::UnloadRenderTexture(self.stage);
            r::UnloadShader(self.light);
            r::UnloadShader(self.terrain);
        }
    }
}
