use crate::geometry::*;
use crate::matchplay::*;
use crate::nature::{Foliage, water};
use crate::showcase::HEROES;
use crate::terrain::{elevation, high_tower, map};
use crate::{hud, spells};
use r::{Camera3D, Color, Model, Texture2D, Vector2, Vector3};
use raylib_sys as r;
use std::cell::Cell;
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

// Keep the tactical projection and its ground markers in the same space.
pub fn map_scale() -> f32 {
    206. / map().bounds.0
}
pub struct Lens {
    pub center: P,
}
impl Lens {
    pub fn at(&self, p: P) -> P {
        P(320., 240. - 0.66144 * elevation(p)) + flat(p - self.center)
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
    (38.8 / HEROES[id].radius).min(33.)
}

pub struct Renderer {
    heroes: [Actor; HEROES.len()],
    assets: std::path::PathBuf,
    card: Cell<Option<(usize, Texture2D)>>,
    field: [Actor; COUNT],
    shrines: [Model; 2],
    wildlife: [Model; 3],
    guard: Model,
    vanguard: Model,
    castle: Model,
    land: Model,
    pub portraits: r::RenderTexture2D,
    scene: r::RenderTexture2D,
    edges: r::Shader,
    frost: Frost,
    pub powers: [Texture2D; 4],
    magic: crate::particles::Magic,
    pub text: r::Font,
    pub numerals: r::Font,
    stage: r::RenderTexture2D,
    terrain: r::Shader,
    shade: i32,
    light: r::Shader,
    clock: i32,
    stream: Model,
    foliage: Foliage,
}

fn shader(program: &str) -> r::Shader {
    shader_pair(None, program)
}
fn shader_pair(vertex: Option<&str>, program: &str) -> r::Shader {
    let shader = if unsafe { r::rlGetVersion() } == r::rlGlVersion::RL_OPENGL_ES_30 as i32 {
        "#version 300 es\nprecision highp float;\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    } else if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        "#version 100\nprecision highp float;\n#define SAMPLE texture2D\n#define OUTPUT gl_FragColor\nvarying vec4 fragColor;\nvarying vec2 fragTexCoord;\n"
    } else {
        "#version 330\n#define SAMPLE texture\n#define OUTPUT finalColor\nin vec4 fragColor;\nin vec2 fragTexCoord;\nout vec4 finalColor;\n"
    };
    let fragment = std::ffi::CString::new(format!("{shader}{}", program)).unwrap();
    let vertex = vertex.map(|source| {
        let prefix = shader.split("#define OUTPUT").next().unwrap();
        let source = if prefix.contains("texture2D") {
            source
                .replace("\nin ", "\nattribute ")
                .replace("\nout ", "\nvarying ")
        } else {
            source.to_owned()
        };
        std::ffi::CString::new(format!("{prefix}{source}")).unwrap()
    });
    unsafe {
        r::LoadShaderFromMemory(
            vertex.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            fragment.as_ptr(),
        )
    }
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
        let wind = shader_pair(
            Some(include_str!("wind.vert")),
            include_str!("terrain.glsl"),
        );
        assert_ne!(
            wind.id,
            unsafe { r::rlGetShaderIdDefault() },
            "wind shader failed"
        );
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
            field: std::array::from_fn(|i| {
                Actor::load(&root.join(format!("{}-field.glb", HEROES[i].asset)))
            }),
            heroes: std::array::from_fn(|i| {
                Actor::load(&root.join(format!("{}.glb", HEROES[i].asset)))
            }),
            assets: root.to_owned(),
            card: Cell::new(None),
            guard: load_model(&root.join("guard.glb")),
            vanguard: load_model(&root.join("vanguard.glb")),
            castle: load_model(&root.join("tower.glb")),
            land,
            portraits: unsafe { r::LoadRenderTexture(512, 512) },
            powers: [
                "abilities.png",
                "abilities-a.png",
                "abilities-b.png",
                "abilities-c.png",
            ]
            .map(|s| load_texture(&root.join(s))),
            shrines: ["lotus.glb", "spring.glb"].map(|s| load_model(&root.join(s))),
            wildlife: ["rabbit.glb", "stag.glb", "terrapin.glb"].map(|s| load_model(&root.join(s))),
            magic: crate::particles::Magic::load(
                &root.join("magic"),
                shader("void main(){ OUTPUT=fragColor; }"),
            ),
            stage,
            terrain,
            shade: unsafe { r::GetShaderLocation(terrain, c"elapsed".as_ptr()) },
            light,
            stream,
            foliage: Foliage::load(root, wind),
            clock: unsafe { r::GetShaderLocation(light, c"elapsed".as_ptr()) },
            numerals: font(
                "inter.ttf",
                34,
                "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZv! .:/+-",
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
                fovy: 5.20,
                projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
            };
            for (i, hero) in self.heroes.iter().enumerate() {
                let col = (i % 4) as i32;
                let row = (i / 4) as i32;
                let x = (col as f32 - 1.5) * 1.3;
                let y = (1.5 - row as f32) * 1.3;
                r::BeginScissorMode(col * 128, row * 128, 128, 128);
                r::BeginMode3D(view);
                hero.draw_at(P(x, 0.), y - 1.66, 11.77, 1., 0., WHITE);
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
    fn landscape(&self, g: &Match, cam: Camera3D, center: P) {
        unsafe {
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
            self.foliage
                .draw(&g.habitat, center, g.time, cam.fovy > 800.);
            r::EndMode3D();
        }
    }

    fn overhead(&self, g: &Match, x: f32, span: f32) {
        let cam = Camera3D {
            position: Vector3 { x, y: 720., z: 0. },
            target: Vector3 { x, y: 0., z: 0. },
            up: Vector3 {
                x: 0.,
                y: 0.,
                z: -1.,
            },
            fovy: span,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        };
        self.landscape(g, cam, P::default());
        unsafe {
            r::BeginMode3D(cam);
        }
        for t in 0..2 {
            let color = if t == 0 {
                rgb(156, 238, 255)
            } else {
                rgb(255, 143, 124)
            };
            draw_model(
                self.shrines[0],
                map().core[t],
                elevation(map().core[t]),
                0.,
                46.,
                color,
            );
            draw_model(
                self.shrines[1],
                map().well[t],
                elevation(map().well[t]),
                0.,
                85.,
                color,
            );
        }
        for (i, &pos) in map().towers.iter().enumerate() {
            if g.tower[i] > 0. {
                draw_model(self.castle, pos, elevation(pos), 0., 23., WHITE);
            }
        }
        for c in &g.camps {
            if c.hp > 0. {
                draw_model(
                    self.wildlife[c.kind],
                    c.pos,
                    2.,
                    0.,
                    [25., 32., 46.][c.kind],
                    WHITE,
                );
            }
        }
        unsafe {
            r::EndMode3D();
        }
    }
    #[cfg(target_os = "macos")]
    pub fn map_export(&self, g: &Match, dir: &Path) {
        unsafe {
            let dst = r::LoadRenderTexture(1920, 1920);
            r::BeginTextureMode(dst);
            r::ClearBackground(INK);
            self.overhead(g, 0., map().bounds.0 * 2.09);
            r::EndTextureMode();
            let mut image = r::LoadImageFromTexture(dst.texture);
            r::ImageFlipVertical(&mut image);
            assert!(r::ExportImage(
                image,
                filename(&dir.join("moonford-map.png")).as_ptr()
            ));
            r::UnloadImage(image);
            r::UnloadRenderTexture(dst);
        }
    }
    pub fn draw(&self, g: &Match, keyboard: bool, bare: bool) {
        let g = g.trial.as_deref().unwrap_or(g);
        let impulse = 0.105 - g.shake;
        let shake = P((impulse * 104. + 1.8).sin(), (impulse * 91.).cos() * 0.64) * (g.shake * 32.);
        let lens = Lens {
            center: g.camera + shake,
        };
        let cam = lens.camera();
        unsafe {
            r::BeginTextureMode(self.scene);
            r::ClearBackground(INK);
        }
        if g.paused && !bare {
            self.overhead(g, 100. / map_scale(), 480. / map_scale());
        } else {
            self.landscape(g, cam, lens.center);
        }
        if !bare && g.gallery {
            self.gallery(g);
        } else if !bare && !g.paused {
            unsafe {
                r::BeginMode3D(cam);
            }
            let visible =
                |p: P| (p.0 - lens.center.0).abs() < 410. && (p.1 - lens.center.1).abs() < 493.;
            for i in 0..2 {
                let tint = if i == 0 {
                    rgb(152, 238, 255)
                } else {
                    rgb(255, 158, 132)
                };
                if visible(map().well[i]) {
                    draw_model(
                        self.shrines[1],
                        map().well[i],
                        elevation(map().well[i]),
                        0.,
                        91.,
                        tint,
                    );
                }
                if g.core[i] > 0. && visible(map().core[i]) {
                    let hidden = g.units.iter().any(|u| {
                        let d = u.pos - map().core[i];
                        u.hp > 0. && d.0.abs() < 50. && (-116. ..28.).contains(&d.1)
                    });
                    if hidden {
                        unsafe {
                            r::rlDisableDepthMask();
                        }
                    }
                    draw_model(
                        self.shrines[0],
                        map().core[i],
                        elevation(map().core[i]),
                        g.time * 13.,
                        49.,
                        if hidden { fade(tint, 0.42) } else { tint },
                    );
                    if hidden {
                        unsafe {
                            r::rlEnableDepthMask();
                        }
                    }
                }
            }
            for c in &g.camps {
                if c.hp <= 0. || !visible(c.pos) {
                    continue;
                }
                let angle = 90. - c.face.1.atan2(c.face.0).to_degrees();
                let tint = if c.warning > 0. {
                    rgb(255, 159, 100)
                } else {
                    WHITE
                };
                let bounce = (g.time * 4. + c.pos.0).sin().max(0.);
                if c.kind == 0 {
                    for offset in [-1., 1.] {
                        draw_model(
                            self.wildlife[0],
                            c.pos + normal(c.face) * offset * 16. + c.face * (-15.),
                            elevation(c.pos) + 1. + 3. * bounce,
                            angle,
                            10.,
                            tint,
                        );
                    }
                }
                draw_model(
                    self.wildlife[c.kind],
                    c.pos,
                    elevation(c.pos) + 1. + bounce * [5., 1., 2.][c.kind],
                    angle,
                    [17., 25., 37.][c.kind],
                    tint,
                );
            }
            // When a unit is on the far side, let the unit draw through
            // the translucent tower without changing its solid footprint.
            let obscures = map().towers.map(|site| {
                let behind = |p: P| {
                    let d = p - site;
                    d.0.abs() < 36. && (-98. ..0.).contains(&d.1)
                };
                g.units.iter().any(|u| u.hp > 0. && behind(u.pos))
                    || g.army.iter().any(|m| behind(m.pos))
            });
            for (i, site) in map().towers.iter().enumerate() {
                if g.tower[i] <= 0. || !visible(*site) {
                    continue;
                }
                let size = if high_tower(i) { 26. } else { 22. };
                if obscures[i] {
                    unsafe {
                        r::rlDisableDepthMask();
                    }
                    draw_model(
                        self.castle,
                        *site,
                        elevation(*site),
                        0.,
                        size,
                        fade(WHITE, 0.32),
                    );
                    unsafe {
                        r::rlEnableDepthMask();
                    }
                } else {
                    draw_model(self.castle, *site, elevation(*site), 0., size, WHITE);
                }
            }
            for mob in &g.army {
                if !visible(mob.pos) {
                    continue;
                }
                draw_model(
                    if mob.vanguard {
                        self.vanguard
                    } else {
                        self.guard
                    },
                    mob.pos,
                    elevation(mob.pos) + if water(mob.pos) { -2. } else { 0. },
                    if mob.velocity.len() > 0.01 {
                        90. - mob.velocity.1.atan2(mob.velocity.0).to_degrees()
                    } else if mob.team == 0 {
                        126.
                    } else {
                        -54.
                    },
                    if mob.vanguard { 22. } else { 14. },
                    if mob.team == 0 {
                        rgb(105, 207, 255)
                    } else {
                        rgb(255, 113, 91)
                    },
                );
            }
            for (id, u) in g.units.iter().enumerate() {
                if u.hp <= 0. || !visible(u.pos) {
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
                self.field[u.hero].draw_at(
                    u.pos,
                    elevation(u.pos) + lift - if water(u.pos) { 3.5 } else { 0. },
                    angle,
                    hero_scale(u.hero),
                    pose,
                    tint,
                );
            }
            self.magic.draw(|brush| spells::battle(brush, g, obscures));
            unsafe {
                r::EndMode3D();
            }
        }
        if !bare && !g.paused {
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

    // Keep only the current full-resolution illustration resident on the handheld.
    fn illustration(&self, id: usize) -> Texture2D {
        if let Some((saved, texture)) = self.card.get() {
            if saved == id {
                return texture;
            }
            unsafe {
                r::UnloadTexture(texture);
            }
            self.card.set(None);
        }
        let texture = load_texture(&self.assets.join(format!("{}.png", HEROES[id].asset)));
        self.card.set(Some((id, texture)));
        texture
    }

    fn gallery(&self, g: &Match) {
        fill(P(0., 0.), 640., 480., fade(rgb(11, 30, 44), 0.62));
        let i = g.chosen;
        let [red, green, blue] = HEROES[i].tint;
        // Keep the longest weapon inside the 370px gap between panels, even
        // at full extension. Use the same foot anchor for art and mesh.
        let scale = HEROES[i].scale();
        let center = P(301., 235. + (1. - scale) * 194.);
        let side = 480. * scale;
        unsafe {
            r::DrawRectangleGradientV(
                0,
                0,
                640,
                480,
                fade(rgb(red, green, blue), 0.24),
                fade(INK, 0.36),
            );
        }
        if g.illustration {
            let tex = self.illustration(i);
            unsafe {
                r::DrawTexturePro(
                    tex,
                    rect(0., 0., tex.width as f32, tex.height as f32),
                    rect(center.0, center.1, side, side),
                    v(P(side * 0.5, side * 0.5)),
                    0.,
                    WHITE,
                );
            }
            return;
        }

        // Match the orthographic camera and first pose in actors.py.
        let view = Camera3D {
            position: Vector3 {
                x: 0.,
                y: 1.20 * scale + 0.56,
                z: 7.15,
            },
            target: Vector3 {
                x: 0.,
                y: 1.20 * scale,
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
        let frame = if g.pose > 0. {
            49. + (1. - g.pose) * 11.9
        } else {
            (g.inspect_time * 20.) % 30.
        };
        let world = view.fovy / 480.;
        unsafe {
            r::BeginMode3D(view);
        }
        self.heroes[i].draw_at(
            P((center.0 - 320.) * world, 0.),
            (240. - center.1) * world,
            11.77 + g.yaw,
            scale,
            frame,
            WHITE,
        );
        unsafe {
            r::EndMode3D();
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
            let a = polar(f * 1.31 + t * 1.54);
            let spread = a * w * 0.52;
            let wing = normal(a) * w * (0.18 + 0.17 * (t * 2.8 + f).cos().abs());
            unsafe {
                r::DrawTriangle(
                    v(p - spread),
                    v(p + wing),
                    v(p + spread),
                    fade(rgb(255, 199, 213), 0.86),
                );
                r::DrawTriangle(
                    v(p - spread),
                    v(p + spread),
                    v(p - wing),
                    fade(rgb(255, 228, 221), 0.9),
                );
            }
        }
    }
    // Check the animated vertices from the same GLBs and animation frames
    // used in combat. Catch changes to poses that outgrow collision discs.
    #[cfg(target_os = "macos")]
    pub fn inspect_clearance(&self) {
        for (id, actor) in self.field.iter().enumerate() {
            let extent = self.animated_radius(actor) * hero_scale(id);
            println!("Hero {id} animated radius {extent}");
            assert!(
                extent > 0. && extent <= crate::terrain::HERO,
                "hero {id} exceeds collision radius"
            );
        }
        for (actor, hero) in self.heroes.iter().zip(&HEROES) {
            let radius = self.animated_radius(actor);
            assert!(
                radius > 0. && radius <= hero.radius,
                "{} extends {radius} in the gallery",
                hero.asset
            );
        }
    }
    #[cfg(target_os = "macos")]
    fn animated_radius(&self, actor: &Actor) -> f32 {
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
        radius
    }
    #[cfg(target_os = "macos")]
    pub fn icon_export(&self, path: &Path) {
        unsafe {
            let dst = r::LoadRenderTexture(512, 512);
            r::BeginTextureMode(dst);
            r::ClearBackground(rgb(30, 103, 110));
            self.disc(P(256., 260.), 229., rgb(255, 218, 129));
            r::DrawCircleGradient(v(P(191., 133.)), 198., CREAM, fade(CREAM, 0.));
            r::BeginMode3D(Camera3D {
                position: Vector3 {
                    x: 0.,
                    y: 1.6,
                    z: 7.,
                },
                target: Vector3 {
                    x: 0.,
                    y: 1.64,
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
            self.heroes[0].draw(P(0., 0.), 11.77, 1., 0., WHITE);
            r::EndMode3D();
            r::EndTextureMode();
            let mut image = r::LoadImageFromTexture(dst.texture);
            r::ImageFlipVertical(&mut image);
            assert!(r::ExportImage(image, filename(path).as_ptr()));
            r::UnloadImage(image);
            r::UnloadRenderTexture(dst);
        }
    }
    // Re-render the real geometry before the handheld resolution pass.
    #[cfg(target_os = "macos")]
    pub fn scenery_export(&self, g: &Match, dir: &Path) {
        unsafe {
            let dst = r::LoadRenderTexture(1600, 1200);
            for (name, center, height) in [
                ("valley", P::default(), 480.),
                ("meadow", P(-129., 80.), 154.),
                ("shrine", P(16., -182.), 201.),
                ("shallows", P(135., 53.), 173.),
            ] {
                let mut cam = Lens { center }.camera();
                cam.fovy = height;
                r::BeginTextureMode(dst);
                r::ClearBackground(INK);
                self.landscape(g, cam, center);
                r::EndTextureMode();
                let mut image = r::LoadImageFromTexture(dst.texture);
                r::ImageFlipVertical(&mut image);
                assert!(r::ExportImage(
                    image,
                    filename(&dir.join(format!("{name}.png"))).as_ptr()
                ));
                r::UnloadImage(image);
            }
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
            for model in [
                self.land,
                self.guard,
                self.vanguard,
                self.castle,
                self.stream,
            ] {
                release_model(model);
            }
            r::UnloadShader(self.edges);
            r::UnloadRenderTexture(self.scene);
            r::UnloadRenderTexture(self.portraits);
            if let Some((_, card)) = self.card.take() {
                r::UnloadTexture(card);
            }
            for tex in self.powers {
                r::UnloadTexture(tex);
            }
            for model in self.shrines.into_iter().chain(self.wildlife) {
                release_model(model);
            }
            r::UnloadFont(self.text);
            r::UnloadFont(self.numerals);
            r::UnloadRenderTexture(self.stage);
            r::UnloadShader(self.light);
            r::UnloadShader(self.terrain);
        }
    }
}
