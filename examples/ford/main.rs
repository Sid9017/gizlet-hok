#[path = "../../src/geometry.rs"]
mod geometry;
mod hud;
mod matchplay;
mod render;
mod spells;
mod terrain;

use gizlet_device_input::{Button, Input as Pad};
use matchplay::{Input, Match, P};
use raylib_sys as r;
use render::Renderer;
use std::path::PathBuf;

struct App {
    game: Match,
    pad: Pad,
    keys: u32,
    renderer: Renderer,
    keyboard: bool,
}

impl App {
    fn input(&mut self) -> Input {
        use Button::*;
        let frame = self.pad.read(unsafe { r::GetTime() });
        let buttons = frame.mapped.bits();
        let last = std::mem::replace(&mut self.keys, buttons);
        let tapped = |button: Button| frame.active(button) && last & button.bit() == 0;
        let held = |button| frame.mapped.down(button);
        self.keyboard = frame.keyboard_is_gamepad;
        let axes = frame.mapped.sticks;
        let dpad = P(
            (held(Right) as i8 - held(Left) as i8) as f32,
            (held(Down) as i8 - held(Up) as i8) as f32,
        );
        let left = P(axes[0].0, axes[0].1);
        let mut right = P(axes[1].0, axes[1].1);
        if self.keyboard && right.1.abs() > 0.2 && dpad.0 != 0. {
            right.0 = dpad.0;
        }
        let shoulders = [L1, L2, R1, R2];
        Input {
            inspect: tapped(Y),
            change: i32::from(tapped(Right)) - i32::from(tapped(Left)),
            motion: if left.len() > 0.1 { left } else { dpad },
            look: right,
            down: shoulders.map(held),
            press: shoulders.map(tapped),
            attack: frame.active(A),
            start: tapped(A),
            cancel: tapped(B),
            switch: tapped(X),
            pause: tapped(Start),
            replay: tapped(Select),
        }
    }
    fn step(&mut self) {
        let input = self.input();
        #[cfg(target_os = "emscripten")]
        let active = unsafe { gizlet_web_active() != 0 };
        #[cfg(not(target_os = "emscripten"))]
        let active = unsafe { r::IsWindowFocused() };
        if active {
            let dt = unsafe { r::GetFrameTime() }.min(0.0667);
            self.game.step(dt, input);
        } else {
            self.game.suspend();
        }
        self.renderer.draw(&self.game, self.keyboard, false);
    }
}

fn assets() -> PathBuf {
    #[cfg(target_os = "emscripten")]
    return PathBuf::from("/assets");
    #[cfg(not(target_os = "emscripten"))]
    {
        if let Some(root) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent()?.parent().map(|v| v.join("assets")))
            && root.join("valley.glb").is_file()
        {
            return root;
        }
        PathBuf::from("examples/ford/assets")
    }
}

fn main() {
    unsafe {
        #[cfg(feature = "gizlet-os")]
        r::InitWindow(0, 0, c"Moonford".as_ptr());
        #[cfg(not(feature = "gizlet-os"))]
        r::InitWindow(640, 480, c"Moonford".as_ptr());
        assert!(r::IsWindowReady(), "Window initialization failed");
        r::SetExitKey(0);
        #[cfg(not(target_os = "emscripten"))]
        r::SetTargetFPS(if cfg!(feature = "gizlet-os") { 30 } else { 60 });
    }
    let app = App {
        game: Match::new(true),
        pad: Pad::default(),
        keys: 0,
        renderer: Renderer::new(&assets()),
        keyboard: false,
    };
    #[cfg(not(target_os = "emscripten"))]
    {
        let mut app = app;
        #[cfg(target_os = "macos")]
        if let Some(path) = std::env::args_os().skip_while(|v| v != "--review").nth(1) {
            let dir = PathBuf::from(path);
            std::fs::create_dir_all(&dir).unwrap();
            app.game.camera = P::default();
            app.renderer.draw(&app.game, false, true);
            app.renderer.capture(&dir.join("terrain.png"));
            let quick = std::env::var_os("FORD_STILLS").is_some();
            unsafe {
                r::SetTargetFPS(0);
            }
            app.renderer.inspect_clearance();
            for (name, axis) in [
                ("west", P(-1., 0.)),
                ("north", P(0., -1.)),
                ("east", P(1., 0.)),
                ("south", P(0., 1.)),
            ] {
                app.game = Match::new(false);
                let pos = terrain::motion(P::default(), axis * 300., terrain::HERO, false);
                app.game.units[0].pos = pos;
                app.game.units[0].face = axis;
                app.game.camera = P(
                    (pos.0 * 0.48).clamp(-82., 82.),
                    (pos.1 * 0.48).clamp(-52., 70.),
                );
                app.renderer.draw(&app.game, false, false);
                app.renderer.capture(&dir.join(format!("wall-{name}.png")));
            }
            for chosen in 0..4 {
                app.game.gallery = true;
                app.game.chosen = chosen;
                app.renderer.draw(&app.game, false, false);
                app.renderer
                    .capture(&dir.join(format!("hero-{chosen}.png")));
            }
            app.game = Match::new(true);
            for i in 0..450 {
                app.game.step(1. / 30., Input::default());
                if quick && ![0, 31, 41, 58, 69, 73, 84, 103, 121, 148, 181, 209, 350].contains(&i)
                {
                    continue;
                }
                app.renderer.draw(&app.game, false, false);
                app.renderer.capture(&dir.join(format!("ford-{i:03}.png")));
            }
            app.game.quit = true;
        }
        while !app.game.quit && !unsafe { r::WindowShouldClose() } {
            app.step();
        }
        drop(app);
        unsafe {
            r::CloseWindow();
        }
    }
    #[cfg(target_os = "emscripten")]
    unsafe {
        gizlet_web_ready();
        emscripten_set_main_loop_arg(tick, Box::into_raw(Box::new(app)).cast(), 0, 1);
    }
}

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn gizlet_web_ready();
    fn gizlet_web_active() -> i32;
    fn emscripten_set_main_loop_arg(
        callback: extern "C" fn(*mut std::ffi::c_void),
        ptr: *mut std::ffi::c_void,
        fps: i32,
        simulate: i32,
    );
}
#[cfg(target_os = "emscripten")]
extern "C" fn tick(ptr: *mut std::ffi::c_void) {
    let app = unsafe { &mut *ptr.cast::<App>() };
    app.step();
    if app.game.quit {
        app.game = Match::new(true);
    }
}
