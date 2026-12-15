use r::{Camera3D, Color, Model, Rectangle, Vector2, Vector3};
use raylib_sys as r;
use riftwatch::battle::{
    Battle, CORES, GATES, Hero, MATCH_SECONDS, Point, Result, Slot, Style, Target, Team,
};
use riftwatch::game::{Game, Screen};
use std::ffi::CString;
use std::path::Path;

pub const WIDTH: i32 = 640;
pub const HEIGHT: i32 = 480;
const INK: Color = rgb(11, 20, 25);
const PANEL: Color = rgb(18, 33, 39);
const LINE: Color = rgb(53, 79, 82);
const CREAM: Color = rgb(247, 232, 193);
const MUTED: Color = rgb(163, 190, 182);
const GOLD: Color = rgb(244, 194, 105);
const TEAL: Color = rgb(86, 220, 208);
const EMBER: Color = rgb(244, 126, 92);
const WHITE: Color = rgb(255, 255, 255);

pub struct View {
    models: [Model; 3],
    screen: r::RenderTexture2D,
}

impl View {
    pub fn new(root: &Path) -> Self {
        let models = ["kite.glb", "anvil.glb", "spire.glb"].map(|name| {
            let filename = CString::new(root.join(name).to_string_lossy().as_bytes()).unwrap();
            unsafe { r::LoadModel(filename.as_ptr()) }
        });
        let screen = unsafe { r::LoadRenderTexture(WIDTH, HEIGHT) };
        unsafe {
            r::SetTextureFilter(
                screen.texture,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            )
        };
        Self { models, screen }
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
        unsafe { r::BeginTextureMode(self.screen) };
        unsafe { r::ClearBackground(INK) };
        match game.screen {
            Screen::Home => self.front(game),
            Screen::Draft => self.draft(game),
            Screen::Battle | Screen::Paused | Screen::Result => self.battle(game),
        }
        unsafe { r::EndTextureMode() };

        unsafe {
            let width = r::GetScreenWidth() as f32;
            let height = r::GetScreenHeight() as f32;
            let scale = (width / WIDTH as f32).min(height / HEIGHT as f32);
            let w = WIDTH as f32 * scale;
            let h = HEIGHT as f32 * scale;
            r::BeginDrawing();
            r::ClearBackground(rgb(5, 11, 14));
            r::DrawTexturePro(
                self.screen.texture,
                rect(0., 0., WIDTH as f32, -HEIGHT as f32),
                rect((width - w) * 0.5, (height - h) * 0.5, w, h),
                v2(0., 0.),
                0.,
                WHITE,
            );
            r::EndDrawing();
        }
    }

    fn front(&self, game: &Game) {
        let camera = make_camera(3., 26.0);
        unsafe {
            r::BeginMode3D(camera);
        }
        draw_terrain(3., game.animation);
        self.spire(Point(10., 1.0), 2.6, 49., WHITE);
        self.model(Hero::Kite, Point(6.1, 3.0), 2.15, -32., WHITE);
        self.model(Hero::Anvil, Point(12.1, 4.4), 1.8, 32., WHITE);
        unsafe {
            r::EndMode3D();
        }
        gradient(0, 0, 640, 480, alpha(INK, 247), alpha(INK, 0));
        fill(0, 438, 640, 42, INK);
        fill(0, 0, 640, 4, GOLD);
        fill(36, 86, 28, 3, GOLD);
        text("THE COPPER CROSSING", 36, 61, 15, GOLD);
        text("RIFTWATCH", 32, 103, 67, CREAM);
        text("An offline 2v2 lane battle", 38, 181, 20, MUTED);
        button("A", "Quick match", 38, 264, 244);
        text("Pick a hero and push the lane.", 38, 327, 16, CREAM);
        text("B  Exit", 37, 453, 15, MUTED);
        right("1 PLAYER + 3 BOTS", 606, 453, 15, MUTED);
    }

    fn draft(&self, game: &Game) {
        fill(0, 0, 640, 4, GOLD);
        text("QUICK MATCH", 28, 24, 14, GOLD);
        text("Choose a hero", 26, 49, 42, CREAM);
        text("Copper Crossing   /   Offline 2v2", 29, 100, 17, MUTED);

        fill(28, 140, 284, 240, rgb(33, 49, 48));
        fill(328, 140, 284, 240, rgb(49, 45, 37));
        let stage = Camera3D {
            position: v3(0., 12.0, 12.5),
            target: v3(0., 1.45, 0.),
            up: v3(0., 1., 0.),
            fovy: 11.2,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        };
        unsafe {
            r::BeginScissorMode(29, 144, 582, 170);
            r::BeginMode3D(stage);
        }
        for (hero, x) in [(Hero::Kite, -3.48), (Hero::Anvil, 3.48)] {
            disk(Point(x, 0.), -0.1, 1.73, 0.22, 32, rgb(67, 78, 65));
            disk(Point(x, 0.), 0., 1.49, 0.07, 32, rgb(109, 100, 72));
            self.model(
                hero,
                Point(x, 0.),
                1.78,
                -37. + (game.animation * 0.92).sin() * 13.,
                WHITE,
            );
        }
        unsafe {
            r::EndMode3D();
            r::EndScissorMode();
        }

        for (hero, x, role, kit) in [
            (
                Hero::Kite,
                28,
                "RANGED  /  SKIRMISHER",
                "Lance  /  Slow  /  Storm rail",
            ),
            (
                Hero::Anvil,
                328,
                "MELEE  /  VANGUARD",
                "Dash  /  Slow  /  Fault sweep",
            ),
        ] {
            let selected = hero == game.selected;
            fill(
                x,
                310,
                284,
                70,
                if selected { rgb(55, 52, 37) } else { PANEL },
            );
            outline(
                x,
                140,
                284,
                240,
                if selected { GOLD } else { LINE },
                if selected { 3. } else { 1. },
            );
            text(hero.name(), x + 13, 319, 29, CREAM);
            text(role, x + 14, 351, 12, if selected { GOLD } else { MUTED });
            text(kit, x + 3, 392, 14, MUTED);
        }
        button("A", "Start match", 383, 424, 229);
        text("D-Pad  Choose     B  Back", 29, 445, 16, CREAM);
    }

    fn battle(&self, game: &Game) {
        let battle = &game.battle;
        let player = battle.fighters[0];
        let camera = make_camera(game.camera_x, 32.0);
        unsafe {
            r::BeginMode3D(camera);
        }
        draw_terrain(game.camera_x, game.animation);
        for team in Team::BOTH {
            let index = team as usize;
            let core = Battle::core(team);
            let gate = Battle::gate(team);
            let tint = team_color(team);
            ground_ring(core, 3.6, 0.09, 0.10, alpha(tint, 156));
            disk(core, 0.12, 1.8, 0.42, 8, rgb(30, 46, 47));
            disk(core, 0.50, 1.37, 0.14, 8, alpha(tint, 220));
            if battle.cores[index] > 0. {
                self.spire(core, 1.55, game.animation * 23., tint);
                if battle.gates[index] > 0. {
                    ground_ring(core, 2.25, 0.18, 0.14, tint);
                }
            }
            if battle.gates[index] > 0. {
                ground_ring(gate, 9.2, 0.065, 0.075, alpha(tint, 95));
                self.spire(gate, 1.30, 0., tint);
            } else {
                disk(gate, 0.08, 1.34, 0.16, 8, rgb(71, 67, 60));
            }
        }
        if let Some(cast) = game.aiming {
            let skill = player.hero.skill(cast.slot);
            if skill.style == Style::Lock {
                ground_ring(player.pos, skill.range, 0.11, 0.12, alpha(GOLD, 207));
                if let Some(target) = cast
                    .target
                    .and_then(|target| battle.target_position(target))
                {
                    ground_ring(
                        target,
                        1.38 + (game.animation * 9.).sin() * 0.12,
                        0.13,
                        0.22,
                        GOLD,
                    );
                }
            } else {
                let end = battle.endpoint(cast.direction, skill.range);
                ribbon(
                    player.pos,
                    end,
                    skill.width.max(0.55),
                    0.11,
                    alpha(GOLD, 105),
                );
                ribbon(player.pos, end, 0.11, 0.12, GOLD);
                let axis = (end - player.pos).unit();
                let wing = Point(-axis.1, axis.0) * 0.66;
                ribbon(end, end - axis * 1.0 + wing, 0.10, 0.13, GOLD);
                ribbon(end, end - axis * 1.0 - wing, 0.10, 0.13, GOLD);
            }
        }
        for drone in &battle.drones {
            if !visible(drone.pos, game.camera_x) {
                continue;
            }
            let tint = team_color(drone.team);
            disk(drone.pos, 0.035, 0.62, 0.025, 8, alpha(INK, 150));
            disk(drone.pos, 0.32, 0.46, 0.45, 5, rgb(96, 95, 72));
            disk(
                drone.pos,
                0.62 + (game.animation * 8. + drone.pos.0).sin() * 0.05,
                0.29,
                0.25,
                5,
                tint,
            );
        }
        for (id, fighter) in battle.fighters.iter().enumerate() {
            if fighter.hp <= 0. || !visible(fighter.pos, game.camera_x) {
                continue;
            }
            disk(fighter.pos, 0.035, 0.93, 0.03, 12, alpha(INK, 165));
            ground_ring(
                fighter.pos,
                1.13,
                0.07,
                if id == 0 { 0.18 } else { 0.08 },
                team_color(fighter.team),
            );
            self.model(
                fighter.hero,
                fighter.pos,
                1.10,
                -fighter.facing.1.atan2(fighter.facing.0).to_degrees(),
                WHITE,
            );
        }
        for trace in &battle.traces {
            if !visible(trace.from, game.camera_x) && !visible(trace.to, game.camera_x) {
                continue;
            }
            let tint = team_color(trace.team);
            let opacity = (trace.remaining * 1050.).clamp(20., 235.) as u8;
            ribbon(
                trace.from,
                trace.to,
                if trace.heavy { 0.46 } else { 0.16 },
                0.21,
                alpha(tint, opacity / 2),
            );
            unsafe {
                r::DrawLine3D(
                    world(trace.from, 0.65),
                    world(trace.to, 0.65),
                    alpha(tint, opacity),
                );
            }
            disk(
                trace.to,
                0.36,
                if trace.heavy { 0.5 } else { 0.27 },
                0.36,
                5,
                alpha(tint, opacity),
            );
        }
        unsafe {
            r::EndMode3D();
        }

        for (id, fighter) in battle.fighters.iter().enumerate() {
            if fighter.hp <= 0. || !visible(fighter.pos, game.camera_x) {
                continue;
            }
            let p = project(camera, fighter.pos, 2.76);
            meter(
                p.x as i32 - 19,
                p.y as i32,
                38,
                5,
                fighter.hp / fighter.hero.health(),
                team_color(fighter.team),
            );
            if id == 0 {
                center("YOU", p.x as i32, p.y as i32 - 14, 10, CREAM);
            }
        }
        for team in Team::BOTH {
            let idx = team as usize;
            for (pos, hp, total, height) in [
                (Battle::gate(team), battle.gates[idx], GATES, 4.1),
                (Battle::core(team), battle.cores[idx], CORES, 4.95),
            ] {
                if hp <= 0. || !visible(pos, game.camera_x) {
                    continue;
                }
                let p = project(camera, pos, height);
                meter(
                    p.x as i32 - 25,
                    p.y as i32,
                    50,
                    6,
                    hp / total,
                    team_color(team),
                );
            }
        }
        if let Some(target) = game.aiming.and_then(|cast| cast.target)
            && let Some(pos) = battle.target_position(target)
        {
            let p = project(camera, pos, 3.6);
            let x = p.x as i32;
            let y = p.y as i32;
            fill(x - 24, y - 10, 48, 13, GOLD);
            center("LOCKED", x, y - 8, 10, INK);
        }
        self.hud(game);
        if game.screen == Screen::Paused {
            dialog("Paused", "A  Resume       B  Hero select", None);
        }
        if game.screen == Screen::Result {
            let title = match battle.outcome {
                Some(Result::Win) => "Victory",
                Some(Result::Loss) => "Defeat",
                _ => "Draw",
            };
            let details = format!("Eliminations  {} : {}", battle.score[0], battle.score[1]);
            dialog(title, "A  Play again       B  Main menu", Some(&details));
        }
    }

    fn hud(&self, game: &Game) {
        let battle = &game.battle;
        let player = battle.fighters[0];
        fill(0, 0, 640, 51, INK);
        fill(0, 50, 640, 1, LINE);
        text("AZURE", 15, 11, 13, TEAL);
        text("EMBER", 89, 11, 13, EMBER);
        text(&battle.score[0].to_string(), 15, 27, 18, CREAM);
        text(&battle.score[1].to_string(), 89, 27, 18, CREAM);
        let seconds = (MATCH_SECONDS - battle.time).max(0.).ceil() as u32;
        center(
            &format!("{:02}:{:02}", seconds / 60, seconds % 60),
            320,
            10,
            23,
            CREAM,
        );
        center("COPPER CROSSING", 320, 35, 10, MUTED);
        text("START  Pause", 526, 18, 14, MUTED);
        minimap(game);

        fill(0, 391, 640, 89, INK);
        fill(0, 391, 640, 1, LINE);
        text(player.hero.name(), 13, 409, 22, CREAM);
        meter(13, 436, 85, 7, player.hp / player.hero.health(), TEAL);
        text(
            &format!(
                "{:03} / {:03}",
                player.hp.ceil() as i32,
                player.hero.health() as i32
            ),
            13,
            450,
            11,
            MUTED,
        );
        for (index, (slot, badge)) in Slot::ALL
            .into_iter()
            .zip(["R1", "L1", "L2", "R2"])
            .enumerate()
        {
            let x = 111 + index as i32 * 128;
            let active = game.aiming.is_some_and(|cast| cast.slot == slot);
            let cooldown = player.cooldown[index];
            let skill = player.hero.skill(slot);
            fill(
                x,
                403,
                119,
                61,
                if active { rgb(57, 50, 36) } else { PANEL },
            );
            outline(
                x,
                403,
                119,
                61,
                if active { GOLD } else { LINE },
                if active { 2. } else { 1. },
            );
            fill(
                x + 6,
                410,
                24,
                17,
                if active { GOLD } else { rgb(47, 74, 76) },
            );
            center(badge, x + 18, 413, 10, if active { INK } else { CREAM });
            text(
                skill.name,
                x + 7,
                437,
                14,
                if cooldown > 0. && index > 0 {
                    MUTED
                } else {
                    CREAM
                },
            );
            if cooldown > 0. && index > 0 {
                right(
                    &format!("{}s", cooldown.ceil() as u16),
                    x + 110,
                    412,
                    13,
                    GOLD,
                );
            } else {
                right(
                    match skill.style {
                        Style::Lock => "LOCK",
                        Style::Line => "LINE",
                        Style::Dash => "DASH",
                    },
                    x + 111,
                    413,
                    10,
                    MUTED,
                );
            }
        }
        if player.hp <= 0. {
            dialog(
                &format!("Respawn in {}", player.respawn.ceil() as i32),
                "Your ally is holding the lane",
                None,
            );
        } else if let Some(cast) = game.aiming {
            let message = if player.hero.skill(cast.slot).style == Style::Lock {
                match cast.target {
                    Some(Target::Hero(_)) => "Hero selected",
                    Some(Target::Drone(_)) => "Drone selected",
                    Some(_) => "Structure selected",
                    None => "Point the right stick toward a target",
                }
            } else {
                "Right stick to aim"
            };
            fill(135, 340, 370, 42, alpha(INK, 234));
            center(message, 320, 345, 15, GOLD);
            center("Release to cast   /   B cancel", 320, 365, 12, CREAM);
        } else if let Some((message, _)) = game.notice {
            fill(205, 352, 230, 30, alpha(INK, 226));
            center(message, 320, 360, 15, CREAM);
        } else if battle.time < 13. {
            fill(111, 351, 418, 30, alpha(INK, 226));
            center(
                "Escort your drones. Break the gate, then the core.",
                320,
                359,
                15,
                CREAM,
            );
        }
    }

    fn model(&self, hero: Hero, at: Point, scale: f32, angle: f32, tint: Color) {
        let index = if hero == Hero::Kite { 0 } else { 1 };
        let model = self.models[index];
        if model.meshCount > 0 {
            unsafe {
                r::DrawModelEx(
                    model,
                    world(at, 0.0),
                    v3(0., 1., 0.),
                    angle,
                    v3(scale, scale, scale),
                    tint,
                );
            }
        }
    }

    fn spire(&self, at: Point, scale: f32, angle: f32, tint: Color) {
        let model = self.models[2];
        if model.meshCount > 0 {
            unsafe {
                r::DrawModelEx(
                    model,
                    world(at, 0.10),
                    v3(0., 1., 0.),
                    angle,
                    v3(scale, scale, scale),
                    tint,
                );
            }
        }
    }
}

impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            r::UnloadRenderTexture(self.screen);
            for model in self.models {
                if model.meshCount > 0 {
                    r::UnloadModel(model);
                }
            }
        }
    }
}

fn make_camera(x: f32, size: f32) -> Camera3D {
    Camera3D {
        position: v3(x, 30., 24.),
        target: v3(x, -0.1, 0.),
        up: v3(0., 1., 0.),
        fovy: size,
        projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
    }
}

fn draw_terrain(camera: f32, time: f32) {
    cube(Point(0., 0.), -0.61, [114., 0.55, 53.], rgb(28, 62, 63));
    cube(Point(0., 0.), -0.32, [103., 0.60, 21.], rgb(85, 91, 68));
    cube(Point(0., 0.), -0.035, [99., 0.07, 9.8], rgb(133, 120, 84));
    for side in [-1., 1.] {
        cube(
            Point(0., side * 5.2),
            -0.05,
            [99., 0.09, 0.24],
            rgb(166, 143, 97),
        );
        cube(
            Point(0., side * 9.72),
            -0.13,
            [101., 0.30, 0.56],
            rgb(53, 63, 52),
        );
        cube(
            Point(0., side * 12.4),
            -0.41,
            [105., 0.20, 2.6],
            rgb(48, 85, 79),
        );
    }
    for i in -12..=12 {
        let x = i as f32 * 4.0;
        if (x - camera).abs() > 24. {
            continue;
        }
        let tint = if i % 2 == 0 {
            rgb(138, 124, 89)
        } else {
            rgb(123, 113, 82)
        };
        cube(Point(x, 0.), 0.004, [3.9, 0.028, 1.22], tint);
        for side in [-1., 1.] {
            let jitter = ((i * 31 + 56) as f32 * 0.7).sin();
            let spot = Point(x + jitter * 0.8, side * (8.85 - jitter.abs() * 1.2));
            let size = 0.53 + jitter.abs() * 0.29;
            disk(spot, 0.22, size, 0.56, 5, rgb(71, 86, 67));
            if i % 3 == 0 {
                disk(spot, 0.67, size * 0.88, 0.60, 5, rgb(96, 106, 71));
                disk(spot, 1.01, size * 0.52, 0.58, 5, rgb(124, 126, 78));
            }
            let ripple = ((time * 1.1 + x).sin() * 14. + 34.) as u8;
            cube(
                Point(x, side * (12.8 + jitter)),
                -0.30,
                [1.9, 0.025, 0.07],
                rgb(ripple, 104, 94),
            );
        }
    }
    for x in [-35., 0., 35.] {
        if (x - camera).abs() < 25. {
            disk(Point(x, 0.), 0.026, 2.85, 0.026, 6, rgb(155, 136, 92));
            ground_ring(Point(x, 0.), 2.25, 0.043, 0.095, rgb(99, 103, 75));
        }
    }
    ground_ring(Point(0., 0.), 0.61, 0.052, 0.16, GOLD);
}

fn minimap(game: &Game) {
    let battle = &game.battle;
    fill(469, 61, 155, 35, alpha(INK, 232));
    outline(469, 61, 155, 35, LINE, 1.);
    fill(479, 78, 135, 2, rgb(112, 113, 84));
    let map = |pos: Point| 547 + (pos.0 * 1.45) as i32;
    for team in Team::BOTH {
        let tint = team_color(team);
        if battle.gates[team as usize] > 0. {
            fill(map(Battle::gate(team)) - 2, 75, 5, 7, tint);
        }
        fill(map(Battle::core(team)) - 3, 74, 7, 10, tint);
    }
    for (i, f) in battle.fighters.iter().enumerate() {
        if f.hp <= 0. {
            continue;
        }
        unsafe {
            r::DrawCircle(
                map(f.pos),
                79 + (f.pos.1 * 0.68) as i32,
                if i == 0 { 3.2 } else { 2.5 },
                if i == 0 { CREAM } else { team_color(f.team) },
            );
        }
    }
}

fn dialog(title: &str, help: &str, detail: Option<&str>) {
    fill(0, 51, 640, 340, alpha(INK, 187));
    fill(132, 137, 376, 155, PANEL);
    outline(132, 137, 376, 155, LINE, 2.);
    fill(284, 137, 72, 3, GOLD);
    center(title, 320, 164, 41, CREAM);
    if let Some(detail) = detail {
        center(detail, 320, 219, 16, MUTED);
    }
    center(help, 320, 253, 15, GOLD);
}

fn button(key: &str, label: &str, x: i32, y: i32, w: i32) {
    fill(x, y, w, 44, GOLD);
    fill(x + 8, y + 8, 28, 28, INK);
    center(key, x + 22, y + 13, 18, GOLD);
    text(label, x + 49, y + 13, 19, INK);
}

fn meter(x: i32, y: i32, w: i32, h: i32, amount: f32, tint: Color) {
    fill(x - 1, y - 1, w + 2, h + 2, INK);
    fill(x, y, w, h, rgb(49, 55, 52));
    fill(x, y, (amount.clamp(0., 1.) * w as f32) as i32, h, tint);
}

fn ground_ring(at: Point, radius: f32, y: f32, width: f32, tint: Color) {
    unsafe {
        r::DrawCircle3D(world(at, y), radius, v3(1., 0., 0.), 90., tint);
    }
    if width > 0.1 {
        unsafe {
            r::DrawCircle3D(world(at, y), radius - width, v3(1., 0., 0.), 90., tint);
        }
    }
}

fn ribbon(from: Point, to: Point, width: f32, y: f32, tint: Color) {
    let direction = (to - from).unit();
    let side = Point(-direction.1, direction.0) * width;
    let a = world(from + side, y);
    let b = world(to + side, y);
    let c = world(to - side, y);
    let d = world(from - side, y);
    unsafe {
        r::DrawTriangle3D(a, b, c, tint);
        r::DrawTriangle3D(a, c, d, tint);
    }
}

fn cube(at: Point, y: f32, [w, h, d]: [f32; 3], tint: Color) {
    unsafe {
        r::DrawCube(world(at, y), w, h, d, tint);
    }
}
fn disk(at: Point, y: f32, radius: f32, height: f32, sides: i32, tint: Color) {
    unsafe {
        r::DrawCylinder(world(at, y), radius * 0.83, radius, height, sides, tint);
    }
}
fn project(camera: Camera3D, at: Point, y: f32) -> Vector2 {
    unsafe { r::GetWorldToScreenEx(world(at, y), camera, WIDTH, HEIGHT) }
}
fn visible(at: Point, camera: f32) -> bool {
    (at.0 - camera).abs() < 23.8
}
fn fill(x: i32, y: i32, w: i32, h: i32, tint: Color) {
    unsafe {
        r::DrawRectangle(x, y, w, h, tint);
    }
}
fn gradient(x: i32, y: i32, w: i32, h: i32, a: Color, b: Color) {
    unsafe {
        r::DrawRectangleGradientH(x, y, w, h, a, b);
    }
}
fn outline(x: i32, y: i32, w: i32, h: i32, width_color: Color, width: f32) {
    unsafe {
        r::DrawRectangleLinesEx(
            rect(x as f32, y as f32, w as f32, h as f32),
            width,
            width_color,
        );
    }
}
fn text(label: &str, x: i32, y: i32, size: i32, tint: Color) {
    let label = CString::new(label).unwrap();
    unsafe {
        r::DrawText(label.as_ptr(), x, y, size, tint);
    }
}
fn measure(label: &str, size: i32) -> i32 {
    let label = CString::new(label).unwrap();
    unsafe { r::MeasureText(label.as_ptr(), size) }
}
fn center(label: &str, x: i32, y: i32, size: i32, tint: Color) {
    text(label, x - measure(label, size) / 2, y, size, tint);
}
fn right(label: &str, x: i32, y: i32, size: i32, tint: Color) {
    text(label, x - measure(label, size), y, size, tint);
}
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}
const fn alpha(c: Color, a: u8) -> Color {
    Color { a, ..c }
}
const fn team_color(team: Team) -> Color {
    match team {
        Team::Blue => TEAL,
        Team::Ember => EMBER,
    }
}
const fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}
const fn v3(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3 { x, y, z }
}
const fn world(at: Point, y: f32) -> Vector3 {
    v3(at.0, y, at.1)
}
const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width,
        height,
    }
}
