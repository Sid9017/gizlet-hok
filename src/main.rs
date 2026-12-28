//! Emerald Gorge (`riftwatch` / `gizlet-hok`) Milestone 1 Entrypoint.
//!
//! Supports Desktop OpenGL 3.3 (60 FPS), Gizlet OS R36S/R36Max2 GLES 3.0 (30 FPS),
//! WebGL 2 (Emscripten), and `--shots <dir>` automated 3D screenshot capture.

mod render;

use gizlet_device_input::{BUTTONS, Button, Frame, Input};
use raylib_sys as r;
use render::{DEFAULT_HEIGHT, DEFAULT_WIDTH, Renderer};
use riftwatch::sim::{CameraMode, Controls, RiverStyle, WorldSim};
use riftwatch::world_spec::{Vec2, bush_zones};
use std::ffi::CString;
use std::path::PathBuf;

struct App {
    sim: WorldSim,
    input: Input,
    prev_buttons: [bool; BUTTONS],
    renderer: Renderer,
    shots: Option<ShotHarness>,
}

struct ShotHarness {
    dir: PathBuf,
    step: usize,
    subframe: u8,
}

impl ShotHarness {
    fn from_args() -> Option<Self> {
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--shots" {
                let dir = args.next().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("dist/shots"));
                let _ = std::fs::create_dir_all(&dir);
                return Some(Self { dir, step: 0, subframe: 0 });
            }
        }
        None
    }

    fn prepare(&self, sim: &mut WorldSim) {
        sim.time = 2.4;
        sim.preview_4_3 = false;
        match self.step {
            0 => {
                // Full 176m x 176m Dota 2 Radiant Forest vs Steam-Forge Dire overview
                sim.camera_mode = CameraMode::Overview;
                sim.river_style = RiverStyle::Dota2Misty;
                sim.set_hero_pos(Vec2::new(-16.5, 16.5), -0.78);
            }
            1 => {
                // Style 0 (Dota 2 Misty Sunken River): Mid stairs, weathered stone curbs, feathered narrow lane & braziers!
                sim.camera_mode = CameraMode::MobaPlay;
                sim.river_style = RiverStyle::Dota2Misty;
                sim.set_hero_pos(Vec2::new(-7.0, 7.0), -0.78);
            }
            2 => {
                // Style 1 (LoL Painterly Shallow Ford): Same Mid river vantage for apples-to-apples river comparison!
                sim.camera_mode = CameraMode::MobaPlay;
                sim.river_style = RiverStyle::LolPainterly;
                sim.set_hero_pos(Vec2::new(-7.0, 7.0), -0.78);
            }
            3 => {
                // Style 2 (HoK Crystal Jade Stream): Same Mid river vantage for apples-to-apples river comparison!
                sim.camera_mode = CameraMode::MobaPlay;
                sim.river_style = RiverStyle::HokCrystalJade;
                sim.set_hero_pos(Vec2::new(-7.0, 7.0), -0.78);
            }
            4 => {
                // Blue Mid T1 & feathered lane / Dota 2 multi-tone forest trees (strictly 1 tower per screen!)
                sim.camera_mode = CameraMode::MobaPlay;
                sim.river_style = RiverStyle::Dota2Misty;
                sim.set_hero_pos(Vec2::new(-19.5, 19.5), -0.78);
            }
            5 => {
                // Tall-Grass MOBA Stealth Bush perched on high-bank overlooking sunken river (4:3 safe guide!)
                sim.camera_mode = CameraMode::MobaPlay;
                sim.river_style = RiverStyle::Dota2Misty;
                let b0 = bush_zones()[0];
                sim.set_hero_pos(b0.center, 0.4);
                sim.preview_4_3 = true;
            }
            6 => {
                // Northeast Dire Steam-Forge volcanic slate base, brick towers, iron ramp & chimneys!
                sim.camera_mode = CameraMode::RedForgeClose;
                sim.river_style = RiverStyle::Dota2Misty;
                sim.set_hero_pos(Vec2::new(45.0, -45.0), 2.35);
            }
            7 => {
                // Southwest Blue Radiant Sanctuary base, crystal obelisks, mossy ancient & spring fountain!
                sim.camera_mode = CameraMode::BlueRadiantClose;
                sim.river_style = RiverStyle::Dota2Misty;
                sim.set_hero_pos(Vec2::new(-45.0, 45.0), -0.78);
            }
            8 => {
                // Live 3D Hero Select stage overlooking the sunken misty river & Dire Steam-Forge skyline
                sim.camera_mode = CameraMode::HeroSelectStage;
                sim.river_style = RiverStyle::Dota2Misty;
            }
            _ => {}
        }
    }

    fn capture(&mut self, sim: &mut WorldSim) {
        // Wait 2 presented frames per shot so macOS Metal swapchain holds the exact current shot in the front buffer!
        self.subframe += 1;
        if self.subframe < 2 {
            return;
        }
        self.subframe = 0;
        const NAMES: [&str; 9] = [
            "01_overview_dota2_gorge.png",
            "02_river_style_a_dota2_misty.png",
            "03_river_style_b_lol_painterly.png",
            "04_river_style_c_hok_jade.png",
            "05_midlane_feathered_road_tower.png",
            "06_tall_grass_stealth_4_3.png",
            "07_dire_steam_forge_base.png",
            "08_blue_radiant_base.png",
            "09_hero_select_live_3d_stage.png",
        ];
        if let Some(name) = NAMES.get(self.step) {
            let path = self.dir.join(name);
            if let Ok(c) = CString::new(path.to_string_lossy().as_bytes()) {
                unsafe {
                    let img = r::LoadImageFromScreen();
                    let ok = r::ExportImage(img, c.as_ptr());
                    r::UnloadImage(img);
                    assert!(ok, "Failed to save screenshot: {}", path.display());
                }
            }
        }
        self.step += 1;
        if self.step >= NAMES.len() {
            sim.quit = true;
        }
    }
}

impl App {
    fn frame(&mut self) {
        let elapsed = unsafe { r::GetTime() };
        let frame = self.input.read(elapsed);
        let dt = unsafe { r::GetFrameTime() }.min(0.05);

        if let Some(shots) = &self.shots {
            shots.prepare(&mut self.sim);
        } else {
            let controls = self.translate(&frame);
            self.sim.step(dt, controls);
        }

        self.renderer.draw(&self.sim);

        if let Some(shots) = &mut self.shots {
            shots.capture(&mut self.sim);
        }
    }

    fn translate(&mut self, frame: &Frame) -> Controls {
        let prev = self.prev_buttons;
        self.prev_buttons = frame.mapped.buttons;
        let pressed = |b: Button| {
            frame.presses[b as usize] || (frame.mapped.down(b) && !prev[b as usize])
        };

        let left = frame.mapped.sticks[0];
        let dpad = Vec2::new(
            i32::from(frame.mapped.down(Button::Right)) as f32
                - i32::from(frame.mapped.down(Button::Left)) as f32,
            i32::from(frame.mapped.down(Button::Down)) as f32
                - i32::from(frame.mapped.down(Button::Up)) as f32,
        );
        let stick = Vec2::new(left.0, left.1);
        let movement = if stick.length() > 0.08 {
            stick
        } else {
            dpad.normalized()
        };

        let key_pressed = |k: r::KeyboardKey| unsafe { r::IsKeyPressed(k as i32) };

        Controls {
            movement,
            toggle_camera: pressed(Button::X) || key_pressed(r::KeyboardKey::KEY_C),
            toggle_mount: pressed(Button::Y) || key_pressed(r::KeyboardKey::KEY_M),
            attack_pulse: pressed(Button::A) || key_pressed(r::KeyboardKey::KEY_SPACE),
            toggle_4_3: pressed(Button::Start) || key_pressed(r::KeyboardKey::KEY_F4),
            toggle_lens: pressed(Button::Select) || key_pressed(r::KeyboardKey::KEY_F5),
            cycle_river_style: key_pressed(r::KeyboardKey::KEY_F6),
            cycle_hero_next: pressed(Button::R1) || key_pressed(r::KeyboardKey::KEY_E),
            cycle_hero_prev: pressed(Button::L1) || key_pressed(r::KeyboardKey::KEY_Q),
            quit: key_pressed(r::KeyboardKey::KEY_ESCAPE),
        }
    }
}

fn asset_root() -> PathBuf {
    #[cfg(target_os = "emscripten")]
    return PathBuf::from("/assets");
    #[cfg(not(target_os = "emscripten"))]
    {
        if let Ok(exe) = std::env::current_exe()
            && let Some(root) = exe
                .parent()
                .and_then(std::path::Path::parent)
                .map(|p| p.join("assets"))
                .filter(|p| p.join("scene/catalog.json").is_file())
        {
            return root;
        }
        PathBuf::from("assets")
    }
}

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn gizlet_web_ready();
    fn emscripten_set_main_loop_arg(
        callback: extern "C" fn(*mut std::ffi::c_void),
        arg: *mut std::ffi::c_void,
        fps: i32,
        simulate_infinite_loop: i32,
    );
    fn emscripten_cancel_main_loop();
}

#[cfg(target_os = "emscripten")]
#[unsafe(no_mangle)]
pub extern "C" fn riftwatch_resize(width: i32, height: i32) {
    if width > 0 && height > 0 {
        unsafe { r::SetWindowSize(width, height) };
    }
}

#[cfg(target_os = "emscripten")]
extern "C" fn tick_web(arg: *mut std::ffi::c_void) {
    let app = unsafe { &mut *arg.cast::<App>() };
    app.frame();
    if app.sim.quit {
        unsafe {
            emscripten_cancel_main_loop();
            let boxed = Box::from_raw(arg.cast::<App>());
            boxed.renderer.unload();
            r::CloseWindow();
        }
    }
}

fn main() {
    #[cfg(not(feature = "gizlet-os"))]
    let (width, height) = (DEFAULT_WIDTH, DEFAULT_HEIGHT);
    #[cfg(feature = "gizlet-os")]
    let (width, height) = (0, 0);

    let shots = ShotHarness::from_args();

    unsafe {
        #[cfg(all(not(feature = "gizlet-os"), not(target_os = "emscripten")))]
        {
            let mut flags = r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32
                | r::ConfigFlags::FLAG_MSAA_4X_HINT as u32;
            if shots.is_some() {
                flags |= r::ConfigFlags::FLAG_WINDOW_HIDDEN as u32;
            }
            r::SetConfigFlags(flags);
        }
        r::InitWindow(width, height, c"Emerald Gorge - Riftwatch".as_ptr());
        if !r::IsWindowReady() {
            eprintln!("Failed to initialize display window.");
            std::process::exit(1);
        }
        r::SetExitKey(0);
        #[cfg(feature = "gizlet-os")]
        r::SetTargetFPS(30);
        #[cfg(all(not(feature = "gizlet-os"), not(target_os = "emscripten")))]
        r::SetTargetFPS(60);
    }

    let app = App {
        sim: WorldSim::new(),
        input: Input::default(),
        prev_buttons: [false; BUTTONS],
        renderer: Renderer::new(&asset_root()),
        shots,
    };

    #[cfg(not(target_os = "emscripten"))]
    {
        let mut app = app;
        while !app.sim.quit && !unsafe { r::WindowShouldClose() } {
            app.frame();
        }
        app.renderer.unload();
        unsafe { r::CloseWindow() };
    }

    #[cfg(target_os = "emscripten")]
    unsafe {
        gizlet_web_ready();
        emscripten_set_main_loop_arg(tick_web, Box::into_raw(Box::new(app)).cast(), 0, 1);
    }
}
