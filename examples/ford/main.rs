mod abilities;
#[allow(dead_code)]
#[path = "../../src/geometry.rs"]
mod geometry;
mod hud;
#[cfg(target_os = "macos")]
mod magic_review;
mod matchplay;
mod nature;
#[cfg(target_os = "macos")]
mod offscreen;
mod particles;
mod render;
mod showcase;
mod sound;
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
    audio: sound::Engine,
    #[cfg(target_os = "emscripten")]
    shown: Option<usize>,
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
            let unlock = input.start
                || input.attack
                || input.motion.len() > 0.1
                || input.press.contains(&true);
            self.game.step(dt, input);
            self.audio.play(self.game.cues, unlock);
        } else {
            self.game.suspend();
        }
        #[cfg(target_os = "emscripten")]
        {
            let id = if self.game.gallery {
                self.game.chosen
            } else {
                self.game.units[0].hero
            };
            if self.shown != Some(id) {
                let hero = &showcase::HEROES[id];
                let labels = abilities::KITS[id].map(|s| s.label).join("|");
                let info =
                    std::ffi::CString::new(format!("{} · {}|{}", hero.name, hero.title, labels))
                        .unwrap();
                unsafe {
                    moonford_hero(id as i32, info.as_ptr());
                }
                self.shown = Some(id);
            }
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

#[cfg(target_os = "macos")]
fn export(path: std::ffi::OsString) {
    use terrain::map;
    let _context = offscreen::Context::new();
    let renderer = Renderer::new(&assets());
    let mut game = Match::new(true);
    let dir = PathBuf::from(path);
    std::fs::create_dir_all(&dir).unwrap();
    if std::env::var_os("FORD_CASTS").is_some() {
        magic_review::export(&renderer, &dir, std::env::var_os("FORD_STILLS").is_some());
        return;
    }
    game.camera = P::default();
    renderer.draw(&game, false, true);
    renderer.capture(&dir.join("terrain.png"));
    renderer.scenery_export(&game, &dir);
    renderer.map_export(&game, &dir);
    // Inspect the three approaches from the attacker's side on both teams.
    let mut inspection = Match::new(false);
    for (i, &crest) in map().citadel.gates.iter().enumerate() {
        for (team, sign) in [(0, 1.), (1, -1.)] {
            inspection.camera = crest * sign;
            renderer.draw(&inspection, true, false);
            renderer.capture(&dir.join(format!("ramp-{team}-{i}.png")));
        }
    }
    for (team, &p) in map().core.iter().enumerate() {
        inspection.camera = p;
        renderer.draw(&inspection, true, false);
        renderer.capture(&dir.join(format!("court-{team}.png")));
    }
    // One breached red lane. Render the actual next wave as it leaves the court.
    let start = terrain::PER_LANE;
    for tier in 0..3 {
        inspection.tower[start + 2 * tier + 1] = 0.;
    }
    for _ in 0..380 {
        inspection.step(1. / 30., Input::default());
    }
    inspection.camera = map().citadel.gates[1];
    renderer.draw(&inspection, true, false);
    renderer.capture(&dir.join("vanguard.png"));
    let mut review = Match::new(false);
    for i in 0..=645 {
        if [0, 80, 160, 290, 435, 645].contains(&i) {
            renderer.draw(&review, true, false);
            renderer.capture(&dir.join(format!("match-{i:03}.png")));
            review.paused = true;
            renderer.draw(&review, true, false);
            renderer.capture(&dir.join(format!("map-{i:03}.png")));
            review.paused = false;
        }
        review.step(
            1. / 30.,
            Input {
                motion: terrain::along_lane(1, 0, review.units[0].pos, 135.) - review.units[0].pos,
                attack: true,
                ..Input::default()
            },
        );
    }
    for (i, &p) in [
        map().roads[0][4],
        map().camps[8],
        map().camps[0],
        map().camps[2],
        map().well[1],
    ]
    .iter()
    .enumerate()
    {
        review.camera = p;
        renderer.draw(&review, true, false);
        renderer.capture(&dir.join(format!("site-{i}.png")));
    }
    if std::env::var_os("FORD_MAP_ONLY").is_some() {
        return;
    }
    let quick = std::env::var_os("FORD_STILLS").is_some();

    renderer.inspect_clearance();
    renderer.icon_export(&dir.join("icon.png"));
    for (name, axis) in [
        ("west", P(-1., 0.)),
        ("north", P(0., -1.)),
        ("east", P(1., 0.)),
        ("south", P(0., 1.)),
    ] {
        game = Match::new(false);
        let pos = terrain::motion(P::default(), axis * 300., terrain::HERO, false);
        game.units[0].pos = pos;
        game.units[0].face = axis;
        game.camera = P(
            (pos.0 * 0.48).clamp(-82., 82.),
            (pos.1 * 0.48).clamp(-52., 70.),
        );
        renderer.draw(&game, false, false);
        renderer.capture(&dir.join(format!("wall-{name}.png")));
    }
    for chosen in 0..showcase::HEROES.len() {
        game.gallery = true;
        game.camera = P::default();
        game.chosen = chosen;
        renderer.draw(&game, false, false);
        renderer.capture(&dir.join(format!("hero-{chosen}.png")));
        game.illustration = true;
        renderer.draw(&game, false, false);
        renderer.capture(&dir.join(format!("card-{chosen}.png")));
        game.illustration = false;
        for (name, yaw, pose) in [("side", 58., 0.), ("strike", 0., 0.325), ("back", 153., 0.)] {
            game.yaw = yaw;
            game.pose = pose;
            renderer.draw(&game, false, false);
            renderer.capture(&dir.join(format!("{name}-{chosen}.png")));
        }
        game.pose = 0.;
        game.yaw = 0.;
    }
    if !quick {
        // Render a continuous traversal using the ordinary player input,
        // collision, water and vegetation systems, with other actors hidden.
        game = Match::new(false);
        game.army.clear();
        for u in &mut game.units[1..] {
            u.hp = 0.;
            u.respawn = 100.;
        }
        game.units[0].pos = P(-54., 18.);
        game.units[0].hp = 240.;
        for i in 0..195 {
            let direction = match i {
                0..=28 => P(-1., 0.20),
                29..=46 => P::default(),
                47..=116 => P(1., -0.20),
                117..=130 => P::default(),
                _ => P(-1., 0.15),
            };
            game.step(
                1. / 30.,
                Input {
                    motion: direction,
                    ..Default::default()
                },
            );
            renderer.draw(&game, false, false);
            renderer.capture(&dir.join(format!("walk-{i:03}.png")));
        }
        for chosen in 0..showcase::HEROES.len() {
            let mut pose = Match::new(false);
            pose.gallery = true;
            pose.camera = P::default();
            pose.chosen = chosen;
            for i in 0..57 {
                pose.step(
                    1. / 30.,
                    Input {
                        start: i == 32,
                        look: P(
                            if i < 19 {
                                0.25
                            } else if i < 34 {
                                -0.38
                            } else {
                                0.
                            },
                            0.,
                        ),
                        ..Default::default()
                    },
                );
                renderer.draw(&pose, false, false);
                renderer.capture(&dir.join(format!("pose-{:03}.png", chosen * 57 + i)));
            }
        }
    }
    game = Match::new(true);
    let mut track = sound::Review::new(15);
    for i in 0..450 {
        game.step(1. / 30., Input::default());
        track.add(i, game.cues);
        if quick
            && ![
                0, 31, 41, 58, 66, 67, 69, 73, 75, 78, 84, 90, 103, 121, 148, 181, 209, 350,
            ]
            .contains(&i)
        {
            continue;
        }
        renderer.draw(&game, false, false);
        renderer.capture(&dir.join(format!("ford-{i:03}.png")));
    }
    if !quick {
        track.write(&dir.join("ford.pcm"));
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    if let Some(path) = std::env::args_os().skip_while(|v| v != "--review").nth(1) {
        export(path);
        return;
    }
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
        audio: sound::Engine::default(),
        #[cfg(target_os = "emscripten")]
        shown: None,
    };
    #[cfg(not(target_os = "emscripten"))]
    {
        let mut app = app;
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
    fn moonford_hero(id: i32, info: *const std::ffi::c_char);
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
