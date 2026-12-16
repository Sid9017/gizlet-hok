mod geometry;
mod view;

use gizlet_device_input::{BUTTONS, Button, Frame, Input};
use raylib_sys as r;
use riftwatch::battle::Point;
use riftwatch::game::{Controls, Game};
use std::path::PathBuf;
use view::View;
#[cfg(not(feature = "gizlet-os"))]
use view::{HEIGHT, WIDTH};

struct App {
    game: Game,
    input: Input,
    buttons: [bool; BUTTONS],
    stick_menu: i8,
    view: View,
    #[cfg(target_os = "macos")]
    preview: Option<Preview>,
}

impl App {
    fn frame(&mut self) {
        let elapsed = unsafe { r::GetTime() };
        let frame = self.input.read(elapsed);
        let dt = unsafe { r::GetFrameTime() }.min(0.05);
        let active = focus();
        let input = self.translate(&frame);
        if active {
            self.game.step(dt, input);
        } else {
            self.game.suspend();
        }
        #[cfg(target_os = "macos")]
        if let Some(preview) = &mut self.preview {
            preview.drive(&mut self.game);
        }
        self.view.draw(&self.game);
        #[cfg(target_os = "macos")]
        if let Some(preview) = &mut self.preview {
            preview.capture(&mut self.game, &self.view);
        }
    }

    fn translate(&mut self, frame: &Frame) -> Controls {
        let previous = self.buttons;
        self.buttons = frame.mapped.buttons;
        let pressed = |button: Button| {
            frame.presses[button as usize]
                || (frame.mapped.down(button) && !previous[button as usize])
        };
        let left = frame.mapped.sticks[0];
        let aim = frame.mapped.sticks[1];
        let dpad = Point(
            i32::from(frame.mapped.down(Button::Right)) as f32
                - i32::from(frame.mapped.down(Button::Left)) as f32,
            i32::from(frame.mapped.down(Button::Down)) as f32
                - i32::from(frame.mapped.down(Button::Up)) as f32,
        );
        let stick_menu = if left.0 < -0.55 {
            -1
        } else if left.0 > 0.55 {
            1
        } else {
            0
        };
        let menu_edge = if self.stick_menu == stick_menu {
            0
        } else {
            stick_menu
        };
        self.stick_menu = stick_menu;
        let left_stick = Point(left.0, left.1);
        let stick_aim = Point(aim.0, aim.1);
        let movement =
            if left_stick.len() > 0.08 || frame.keyboard_is_gamepad && stick_aim.len() > 0.15 {
                left_stick
            } else {
                dpad.unit()
            };

        // Gizlet's default virtual right stick has up/down keys. When one is held,
        // horizontal D-pad input completes the aim vector for keyboard play.
        let aim = if frame.keyboard_is_gamepad && stick_aim.1.abs() > 0.1 {
            Point(dpad.0, stick_aim.1).unit()
        } else {
            stick_aim
        };
        let skill_buttons = [Button::R1, Button::L1, Button::L2, Button::R2];
        Controls {
            movement,
            aim,
            held: skill_buttons.map(|b| frame.mapped.down(b)),
            tapped: skill_buttons.map(pressed),
            confirm: pressed(Button::A),
            back: pressed(Button::B),
            pause: pressed(Button::Start),
            left: pressed(Button::Left) || menu_edge < 0,
            right: pressed(Button::Right) || menu_edge > 0,
            previous_target: pressed(Button::Y),
            next_target: pressed(Button::X),
        }
    }
}

fn focus() -> bool {
    #[cfg(target_os = "emscripten")]
    return unsafe { gizlet_web_active() != 0 };
    #[cfg(not(target_os = "emscripten"))]
    unsafe {
        r::IsWindowFocused()
    }
}

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn gizlet_web_active() -> std::ffi::c_int;
    fn gizlet_web_ready();
    fn emscripten_set_main_loop_arg(
        callback: extern "C" fn(*mut std::ffi::c_void),
        arg: *mut std::ffi::c_void,
        fps: i32,
        simulate_infinite_loop: i32,
    );
    fn emscripten_cancel_main_loop();
}

fn asset_root() -> PathBuf {
    #[cfg(target_os = "emscripten")]
    return PathBuf::from("/assets");
    #[cfg(not(target_os = "emscripten"))]
    {
        if let Ok(executable) = std::env::current_exe()
            && let Some(root) = executable
                .parent()
                .and_then(std::path::Path::parent)
                .map(|root| root.join("assets"))
                .filter(|root| root.join("kite.glb").is_file())
        {
            return root;
        }
        PathBuf::from("assets")
    }
}

fn main() {
    #[cfg(not(feature = "gizlet-os"))]
    let (width, height) = (WIDTH, HEIGHT);
    #[cfg(feature = "gizlet-os")]
    let (width, height) = (0, 0);
    unsafe {
        #[cfg(all(not(feature = "gizlet-os"), not(target_os = "emscripten")))]
        r::SetConfigFlags(r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32);
        r::InitWindow(width, height, c"Riftwatch".as_ptr());
        if !r::IsWindowReady() {
            eprintln!("Riftwatch could not initialize the display.");
            std::process::exit(1);
        }
        r::SetExitKey(0);
        #[cfg(not(target_os = "emscripten"))]
        r::SetTargetFPS(60);
    }
    let app = App {
        game: Game::default(),
        input: Input::default(),
        buttons: [false; BUTTONS],
        stick_menu: 0,
        view: View::new(&asset_root()),
        #[cfg(target_os = "macos")]
        preview: Preview::from_args(),
    };
    #[cfg(not(target_os = "emscripten"))]
    {
        let mut app = app;
        while !app.game.quit && !unsafe { r::WindowShouldClose() } {
            app.frame();
        }
        drop(app);
        unsafe { r::CloseWindow() };
    }
    #[cfg(target_os = "emscripten")]
    unsafe {
        gizlet_web_ready();
        emscripten_set_main_loop_arg(tick_web, Box::into_raw(Box::new(app)).cast(), 0, 1);
    }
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
    if app.game.quit {
        unsafe {
            emscripten_cancel_main_loop();
            drop(Box::from_raw(arg.cast::<App>()));
            r::CloseWindow();
        }
    }
}

#[cfg(target_os = "macos")]
struct Preview {
    directory: PathBuf,
    frame: u8,
}

#[cfg(target_os = "macos")]
impl Preview {
    fn from_args() -> Option<Self> {
        let mut args = std::env::args_os().skip(1);
        if args.next()? != "--preview" {
            return None;
        }
        Some(Self {
            directory: args.next()?.into(),
            frame: 0,
        })
    }

    fn drive(&mut self, game: &mut Game) {
        use riftwatch::battle::{Cast, Slot, Target};
        use riftwatch::game::Screen;
        game.animation = 0.45;
        match self.frame {
            0 => game.screen = Screen::Home,
            1 | 4 | 6 | 7 => {
                game.show_model = self.frame >= 6;
                game.screen = Screen::Draft;
                game.selected = if matches!(self.frame, 1 | 6) {
                    riftwatch::battle::Hero::Kite
                } else {
                    riftwatch::battle::Hero::Anvil
                };
            }
            5 => {
                game.screen = Screen::Battle;
                game.battle = riftwatch::battle::Battle::new(game.selected);
                game.camera_x = -29.;
                game.aiming = None;
                game.battle.time = 18.;
                game.battle.fighters[0].pos = Point(-30., 2.2);
                game.battle.fighters[1].pos = Point(-25., -3.2);
            }
            2 | 3 => {
                game.screen = Screen::Battle;
                game.camera_x = 1.;
                game.battle.time = 46.;
                game.battle.traces.clear();
                game.battle.fighters[0].cooldown = [0.; 4];
                for (fighter, pos) in game.battle.fighters.iter_mut().zip([
                    Point(-5., 2.6),
                    Point(-5.6, -3.5),
                    Point(4., 3.1),
                    Point(4.8, -4.),
                ]) {
                    fighter.pos = pos;
                }
                for minion in &mut game.battle.minions {
                    if minion.lane == riftwatch::battle::Lane::Middle && minion.pos.0.abs() > 20. {
                        minion.pos.0 *= 0.105;
                    }
                }
                let (slot, aim, target) = if self.frame == 2 {
                    (Slot::First, Point(10., -4.).unit(), None)
                } else {
                    (Slot::Second, Point(1., 0.), Some(Target::Hero(2)))
                };
                game.aiming = Some(Cast {
                    slot,
                    direction: aim,
                    target,
                });
            }
            _ => {}
        }
    }

    fn capture(&mut self, game: &mut Game, view: &View) {
        use std::ffi::CString;
        let file = [
            "home.png",
            "draft.png",
            "direction.png",
            "lock.png",
            "anvil.png",
            "beacon.png",
            "model-kite.png",
            "model-anvil.png",
        ][self.frame as usize];
        let path = self.directory.join(file);
        let name = CString::new(path.to_string_lossy().as_bytes()).unwrap();
        view.capture(&name);
        self.frame += 1;
        if self.frame == 8 {
            game.quit = true;
        }
    }
}
