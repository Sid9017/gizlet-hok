use r::{Camera3D, Color, Model, Rectangle, Texture2D, Vector2, Vector3};
use raylib_sys as r;
use riftwatch::battle::{Hero, Point, Team};
use riftwatch::game::{Game, Screen};
use std::f32::consts::TAU;
use std::ffi::CString;
use std::path::Path;

mod crossing;
mod lighting;
mod lobby;
use lighting::Lighting;

pub const WIDTH: i32 = 640;
pub const HEIGHT: i32 = 480;
const INK: Color = rgb(7, 17, 37);
const WHITE: Color = rgb(255, 255, 255);
const PEARL: Color = rgb(255, 248, 221);
const GOLD: Color = rgb(255, 211, 126);
const CYAN: Color = rgb(85, 230, 255);
const RED: Color = rgb(255, 86, 74);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}
const fn alpha(color: Color, a: u8) -> Color {
    Color { a, ..color }
}
const fn team_color(team: Team) -> Color {
    match team {
        Team::Blue => CYAN,
        Team::Ember => RED,
    }
}
const fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}
const fn world(p: Point, y: f32) -> Vector3 {
    Vector3 { x: p.0, y, z: p.1 }
}
const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width,
        height,
    }
}
fn filename(path: &Path) -> CString {
    CString::new(path.to_string_lossy().as_bytes()).unwrap()
}

fn load_texture(path: &Path) -> Texture2D {
    unsafe {
        let mut texture = r::LoadTexture(filename(path).as_ptr());
        assert!(texture.id != 0, "Missing texture {}", path.display());
        r::GenTextureMipmaps(&mut texture);
        r::SetTextureFilter(texture, r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
        texture
    }
}
fn load_model(path: &Path) -> Model {
    let model = unsafe { r::LoadModel(filename(path).as_ptr()) };
    assert!(model.meshCount > 0, "Missing geometry {}", path.display());
    // Every model owns the diffuse texture embedded in its GLB. Minification
    // filtering keeps embroidery readable as the camera pulls back.
    for_each_texture(model, |texture| unsafe {
        r::GenTextureMipmaps(texture);
        r::SetTextureFilter(*texture, r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
    });
    model
}

fn for_each_texture(model: Model, mut apply: impl FnMut(&mut Texture2D)) {
    // The default map is shared by all untextured primitives and belongs to raylib.
    unsafe {
        let mut seen = vec![0, r::rlGetTextureIdDefault()];
        for i in 0..model.materialCount as usize {
            let albedo = &mut (*(*model.materials.add(i)).maps).texture;
            if !seen.contains(&albedo.id) {
                seen.push(albedo.id);
                apply(albedo);
            }
        }
    }
}

fn release_model(model: Model) {
    for_each_texture(model, |texture| unsafe { r::UnloadTexture(*texture) });
    unsafe {
        r::UnloadModel(model);
    }
}

struct Actor {
    model: Model,
    clips: *mut r::ModelAnimation,
    count: i32,
}
impl Actor {
    fn load(path: &Path) -> Self {
        let model = load_model(path);
        let mut count = 0;
        let clips = unsafe { r::LoadModelAnimations(filename(path).as_ptr(), &mut count) };
        assert!(
            count > 0 && !clips.is_null() && unsafe { r::IsModelAnimationValid(model, *clips) },
            "Missing skeleton {}",
            path.display()
        );
        Self {
            model,
            clips,
            count,
        }
    }
    fn draw(&self, at: Point, angle: f32, size: f32, pose: f32, tint: Color) {
        // The 24 fps Blender timeline is resampled at 60 fps by raylib.
        unsafe {
            r::UpdateModelAnimation(self.model, *self.clips, pose * 2.5);
        }
        draw_model(self.model, at, 0., angle, size, tint);
    }
}
impl Drop for Actor {
    fn drop(&mut self) {
        unsafe {
            r::UnloadModelAnimations(self.clips, self.count);
            release_model(self.model);
        }
    }
}
fn draw_model(model: Model, at: Point, y: f32, angle: f32, size: f32, tint: Color) {
    unsafe {
        r::DrawModelEx(
            model,
            world(at, y),
            Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            angle,
            Vector3 {
                x: size,
                y: size,
                z: size,
            },
            tint,
        );
    }
}

pub struct View {
    heroes: [Actor; 2],
    spire: Model,
    sentry: Model,
    crossing: Model,
    segments: Vec<r::BoundingBox>,
    light: Lighting,
    screen: r::RenderTexture2D,
    portraits: Texture2D,
    art: [Texture2D; 2],
    fountain: Model,
    skills: Texture2D,
    interface: r::Font,
    brush: r::Font,
    numbers: r::Font,
    chinese: bool,
}

impl View {
    pub fn new(root: &Path) -> Self {
        let load_font = |file: &Path, size, alphabet: &str| {
            let mut codes: Vec<_> = alphabet.chars().map(|c| c as i32).collect();
            if !file.ends_with("text.ttf") {
                codes.push(63);
            }
            codes.sort_unstable();
            codes.dedup();
            unsafe {
                let font = r::LoadFontEx(
                    filename(file).as_ptr(),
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
        let numbers = load_font(
            &root.join("ui/inter.ttf"),
            36,
            &(32u8..127).map(char::from).collect::<String>(),
        );
        let chinese = std::env::var("GIZLET_LANG").map_or(true, |lang| !lang.starts_with("en"));
        let system = std::env::var_os("GIZLET_FONT_DIR")
            .map(std::path::PathBuf::from)
            .map(|dir| dir.join("GizletSans-Bold.ttf"))
            .filter(|font| font.is_file());
        let font_file = system.unwrap_or_else(|| root.join("ui/text.ttf"));
        let interface = load_font(&font_file, 32, include_str!("../assets/ui/characters.txt"));
        let brush = load_font(
            &root.join("ui/title.ttf"),
            82,
            "裂隙守望翎岚烈铸胜利失败平局",
        );
        let screen = unsafe { r::LoadRenderTexture(WIDTH, HEIGHT) };
        unsafe {
            r::SetTextureFilter(
                screen.texture,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
        }
        let heroes = ["kite.glb", "anvil.glb"].map(|file| Actor::load(&root.join(file)));
        let crossing = load_model(&root.join("crossing.glb"));
        let spire = load_model(&root.join("spire.glb"));
        let sentry = load_model(&root.join("sentry.glb"));
        let fountain = load_model(&root.join("fountain.glb"));
        let light = Lighting::new();
        light.apply(crossing, true);
        for model in [heroes[0].model, heroes[1].model, spire, sentry] {
            light.apply(model, false);
        }
        let segments = (0..crossing.meshCount as usize)
            .map(|index| unsafe { r::GetMeshBoundingBox(*crossing.meshes.add(index)) })
            .collect();
        Self {
            heroes,
            crossing,
            segments,
            light,
            spire,
            sentry,
            fountain,
            art: ["ui/kite.png", "ui/anvil.png"].map(|file| load_texture(&root.join(file))),
            portraits: load_texture(&root.join("ui/duo.png")),
            skills: load_texture(&root.join("ui/skills.png")),
            screen,
            interface,
            numbers,
            brush,
            chinese,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn capture(&self, path: &std::ffi::CStr) {
        unsafe {
            let mut image = r::LoadImageFromTexture(self.screen.texture);
            r::ImageFlipVertical(&mut image);
            r::ExportImage(image, path.as_ptr());
            r::UnloadImage(image);
        }
    }

    pub fn draw(&self, game: &Game) {
        unsafe {
            r::BeginTextureMode(self.screen);
            r::ClearBackground(INK);
        }
        match game.screen {
            Screen::Home => self.front(game),
            Screen::Draft => self.draft(game),
            _ => self.battle(game),
        }
        unsafe {
            r::EndTextureMode();
            let width = r::GetScreenWidth() as f32;
            let height = r::GetScreenHeight() as f32;
            let scale = (width / WIDTH as f32).min(height / HEIGHT as f32);
            let w = WIDTH as f32 * scale;
            let h = HEIGHT as f32 * scale;
            r::BeginDrawing();
            r::ClearBackground(rgb(4, 9, 18));
            r::DrawTexturePro(
                self.screen.texture,
                rect(0., 0., WIDTH as f32, -HEIGHT as f32),
                rect((width - w) / 2., (height - h) / 2., w, h),
                v(0., 0.),
                0.,
                WHITE,
            );
            r::EndDrawing();
        }
    }

    fn tr<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.chinese { zh } else { en }
    }
    fn hero_name(&self, hero: Hero) -> &'static str {
        self.tr(
            if hero == Hero::Kite {
                "翎岚"
            } else {
                "烈铸"
            },
            hero.name(),
        )
    }
    fn text(&self, label: &str, x: i32, y: i32, size: i32, color: Color) {
        let font = if label.is_ascii() {
            self.numbers
        } else {
            self.interface
        };
        label_at(font, label, x, y, size, color)
    }
    fn title(&self, label: &str, x: i32, y: i32, size: i32) {
        let font = if label.is_ascii() {
            self.numbers
        } else {
            self.brush
        };
        label_at(font, label, x + 2, y + 3, size, alpha(INK, 210));
        label_at(font, label, x, y, size, PEARL);
    }
    fn prompt(&self, key: &str, label: &str, x: i32, y: i32) {
        disk(x as f32, y as f32, 10., GOLD);
        self.text(key, x, y, 15, INK);
        self.text(label, x + 48, y, 17, WHITE);
    }

    fn skill(&self, index: usize, x: f32, y: f32, radius: f32, cooldown: f32, active: bool) {
        let tint = if active { GOLD } else { rgb(172, 193, 210) };
        if active {
            glow(v(x, y), radius + 14., alpha(GOLD, 150));
        }
        disk(x, y, radius + 3., INK);
        disk(x, y, radius + 1.5, tint);
        let center = v(
            if index.is_multiple_of(2) { 0.25 } else { 0.75 },
            if index < 2 { 0.25 } else { 0.75 },
        );
        round_texture(self.skills, v(x, y), radius, center, 0.246);
        if cooldown > 0. {
            disk(x, y, radius, alpha(INK, 186));
            self.text(
                &format!("{}", cooldown.ceil() as u32),
                x as i32,
                y as i32,
                23,
                WHITE,
            );
        }
    }

    fn portrait(&self, hero: Hero, x: f32, y: f32, radius: f32) {
        let center = match hero {
            Hero::Kite => v(0.317, 0.251),
            Hero::Anvil => v(0.695, 0.239),
        };
        round_texture(self.portraits, v(x, y), radius, center, 0.116);
    }
}

impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            for model in [self.crossing, self.spire, self.sentry, self.fountain] {
                release_model(model);
            }
            for texture in [self.portraits, self.skills, self.art[0], self.art[1]] {
                r::UnloadTexture(texture);
            }
            for font in [self.interface, self.numbers, self.brush] {
                r::UnloadFont(font);
            }
            r::UnloadRenderTexture(self.screen);
        }
    }
}

fn label_at(font: r::Font, label: &str, x: i32, y: i32, size: i32, color: Color) {
    let text = CString::new(label).unwrap();
    let size = size as f32;
    unsafe {
        let bounds = r::MeasureTextEx(font, text.as_ptr(), size, 0.);
        r::DrawTextEx(
            font,
            text.as_ptr(),
            v(
                (x as f32 - bounds.x * 0.5).round(),
                (y as f32 - bounds.y * 0.5).round(),
            ),
            size,
            0.,
            color,
        );
    }
}

fn round_texture(tex: Texture2D, p: Vector2, radius: f32, uv: Vector2, span: f32) {
    // Sample a circular crop directly from the atlas. No render target switches.
    let aspect = tex.width as f32 / tex.height as f32;
    unsafe {
        r::rlSetTexture(tex.id);
        r::rlBegin(r::RL_TRIANGLES as i32);
        r::rlColor4ub(255, 255, 255, 255);
        for i in 0..32 {
            r::rlTexCoord2f(uv.x, uv.y);
            r::rlVertex2f(p.x, p.y);
            for j in [i + 1, i] {
                let (dy, dx) = (TAU * j as f32 / 32.).sin_cos();
                r::rlTexCoord2f(uv.x + dx * span, uv.y + dy * span * aspect);
                r::rlVertex2f(p.x + dx * radius, p.y + dy * radius);
            }
        }
        r::rlEnd();
        r::rlSetTexture(0);
    }
}
fn fill(x: i32, y: i32, w: i32, h: i32, c: Color) {
    unsafe {
        r::DrawRectangle(x, y, w, h, c);
    }
}
fn fade(y: i32, height: i32, a: Color, b: Color) {
    unsafe {
        r::DrawRectangleGradientV(0, y, WIDTH, height, a, b);
    }
}
fn line(a: Vector2, b: Vector2, width: f32, color: Color) {
    unsafe {
        r::DrawLineEx(a, b, width, color);
    }
}
fn disk(x: f32, y: f32, radius: f32, c: Color) {
    unsafe {
        r::DrawCircleV(v(x, y), radius, c);
    }
}
fn glow(p: Vector2, radius: f32, c: Color) {
    unsafe {
        r::DrawCircleGradient(p, radius, c, alpha(c, 0));
    }
}
fn ring(p: Vector2, radius: f32, width: f32, c: Color) {
    unsafe {
        r::DrawRing(p, radius - width, radius, 0., 360., 48, c);
    }
}
fn shadow(p: Vector2, w: f32) {
    unsafe {
        for size in [1., 0.78, 0.57] {
            r::DrawEllipseV(p, w * size, w * 0.425 * size, alpha(INK, 66));
        }
    }
}
fn project(camera: Camera3D, at: Point, y: f32) -> Vector2 {
    unsafe { r::GetWorldToScreenEx(world(at, y), camera, WIDTH, HEIGHT) }
}
