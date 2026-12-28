//! Milestone 1 Interactive Big Map Explorer, Stride-Locked Movement, Mount,
//! 22-Bush Tall-Grass Stealth State Machine, and Camera Rig.

use crate::heroes::{HEROES_50, HeroSpec};
use crate::world_spec::{
    HERO_SELECT_PEDESTAL, PLAYABLE_HALF, PropPlacement, SolidCollider, Vec2, build_scene_props,
    bush_at, solid_colliders, terrain_y,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    /// Classic 48.7° MOBA gameplay tracking camera
    MobaPlay,
    /// Full 128m x 128m panoramic map overview (SW Nature vs NE Industry)
    Overview,
    /// Live 3D Hero Select stage beside the jade river on the mossy stone pedestal
    HeroSelectStage,
    /// Close-up showcase of Northeast Red Steam-Forge base & towers
    RedForgeClose,
    /// Close-up showcase of Southwest Blue Radiant Sanctuary base & towers
    BlueRadiantClose,
}

impl CameraMode {
    pub fn next(self) -> Self {
        match self {
            Self::MobaPlay => Self::Overview,
            Self::Overview => Self::HeroSelectStage,
            Self::HeroSelectStage => Self::RedForgeClose,
            Self::RedForgeClose => Self::BlueRadiantClose,
            Self::BlueRadiantClose => Self::MobaPlay,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::MobaPlay => "MOBA 52 DEG",
            Self::Overview => "176M OVERVIEW",
            Self::HeroSelectStage => "3D HERO STAGE",
            Self::RedForgeClose => "RED STEAM-FORGE",
            Self::BlueRadiantClose => "BLUE RADIANT BASE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StealthState {
    Visible,
    /// Hidden inside tall grass bush `bush_id` (enemies outside have zero visibility)
    HiddenInBush(u8),
    /// Inside tall grass, temporarily revealed after attacking/casting (countdown seconds)
    RevealedInBush(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiverStyle {
    /// Style A: Dota 2 sunken atmospheric slate-teal water + transparent muddy-cobble shallows + drifting valley mist
    Dota2Misty,
    /// Style B: League of Legends painterly turquoise shallow ford + curling hand-drawn foam arcs
    LolPainterly,
    /// Style C: Honor of Kings luminous crystal jade + golden pebble shallows & soft ripple rings
    HokCrystalJade,
}

impl RiverStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Dota2Misty => Self::LolPainterly,
            Self::LolPainterly => Self::HokCrystalJade,
            Self::HokCrystalJade => Self::Dota2Misty,
        }
    }

    pub fn index(self) -> f32 {
        match self {
            Self::Dota2Misty => 0.0,
            Self::LolPainterly => 1.0,
            Self::HokCrystalJade => 2.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dota2Misty => "STYLE D GOUACHE",
            Self::LolPainterly => "LOL PAINTERLY",
            Self::HokCrystalJade => "HOK JADE",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub movement: Vec2,
    pub toggle_camera: bool,
    pub toggle_mount: bool,
    pub attack_pulse: bool,
    pub toggle_4_3: bool,
    pub toggle_lens: bool,
    pub cycle_river_style: bool,
    pub cycle_hero_next: bool,
    pub cycle_hero_prev: bool,
    pub quit: bool,
}

pub struct WorldSim {
    pub time: f32,
    pub hero_index: usize,
    pub hero_pos: Vec2,
    pub hero_y: f32,
    pub hero_yaw: f32,
    pub mounted: bool,
    pub stride_phase: f32,
    pub current_speed: f32,
    pub reveal_timer: f32,
    pub stealth: StealthState,
    pub camera_mode: CameraMode,
    pub river_style: RiverStyle,
    pub preview_4_3: bool,
    pub lens_distortion: bool,
    pub quit: bool,
    pub props: Vec<PropPlacement>,
    pub colliders: Vec<SolidCollider>,
}

impl Default for WorldSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldSim {
    pub fn new() -> Self {
        let props = build_scene_props();
        let colliders = solid_colliders(&props);
        let start = Vec2::new(-16.5, 16.5);
        // Default to J01 Ravenscar (index 20) from Starter 10
        let hero_index = HEROES_50
            .iter()
            .position(|h| h.id == "J01")
            .unwrap_or(0);
        Self {
            time: 0.0,
            hero_index,
            hero_pos: start,
            hero_y: terrain_y(start.x, start.z),
            hero_yaw: -std::f32::consts::FRAC_PI_4,
            mounted: false,
            stride_phase: 0.0,
            current_speed: 0.0,
            reveal_timer: 0.0,
            stealth: StealthState::Visible,
            camera_mode: CameraMode::MobaPlay,
            river_style: RiverStyle::Dota2Misty,
            preview_4_3: false,
            lens_distortion: true,
            quit: false,
            props,
            colliders,
        }
    }

    pub fn hero(&self) -> &'static HeroSpec {
        &HEROES_50[self.hero_index]
    }

    pub fn set_hero_pos(&mut self, pos: Vec2, yaw: f32) {
        self.hero_pos = pos;
        self.hero_y = terrain_y(pos.x, pos.z);
        self.hero_yaw = yaw;
        self.refresh_stealth();
    }

    fn refresh_stealth(&mut self) {
        if let Some(bush_id) = bush_at(self.hero_pos.x, self.hero_pos.z) {
            self.stealth = if self.reveal_timer > 0.0 {
                StealthState::RevealedInBush(bush_id)
            } else {
                StealthState::HiddenInBush(bush_id)
            };
        } else {
            self.stealth = StealthState::Visible;
        }
    }

    pub fn step(&mut self, dt: f32, input: Controls) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;

        if input.quit {
            self.quit = true;
            return;
        }
        if input.toggle_camera {
            self.camera_mode = self.camera_mode.next();
        }
        if input.toggle_4_3 {
            self.preview_4_3 = !self.preview_4_3;
        }
        if input.toggle_lens {
            self.lens_distortion = !self.lens_distortion;
        }
        if input.cycle_river_style {
            self.river_style = self.river_style.next();
        }
        if input.cycle_hero_next {
            self.cycle_starter(1);
        }
        if input.cycle_hero_prev {
            self.cycle_starter(-1);
        }
        if input.toggle_mount {
            self.mounted = !self.mounted;
        }
        if input.attack_pulse {
            self.mounted = false;
            self.reveal_timer = 2.0;
        }
        if self.reveal_timer > 0.0 {
            self.reveal_timer = (self.reveal_timer - dt).max(0.0);
        }

        // Stride-locked movement (zero foot-sliding contract!)
        let hero = self.hero();
        let move_vec = input.movement;
        let mag = move_vec.length().min(1.0);
        if mag > 0.08 && self.camera_mode != CameraMode::HeroSelectStage {
            let dir = move_vec.normalized();
            let mult = if self.mounted { 1.30 } else { 1.0 };
            let target_speed = hero.speed_mps * mult * mag;
            let next = Vec2::new(
                (self.hero_pos.x + dir.x * target_speed * dt)
                    .clamp(-PLAYABLE_HALF + 2.0, PLAYABLE_HALF - 2.0),
                (self.hero_pos.z + dir.z * target_speed * dt)
                    .clamp(-PLAYABLE_HALF + 2.0, PLAYABLE_HALF - 2.0),
            );
            let resolved = self.resolve_collisions(next, hero.radius_m);
            let moved = self.hero_pos.distance(resolved);
            self.hero_pos = resolved;
            self.hero_y = terrain_y(resolved.x, resolved.z);
            self.hero_yaw = dir.x.atan2(dir.z);
            self.current_speed = if dt > 1e-5 { moved / dt } else { 0.0 };
            self.stride_phase =
                (self.stride_phase + (self.current_speed / hero.full_stride_m) * dt).fract();
        } else {
            self.current_speed = 0.0;
        }

        self.refresh_stealth();
    }

    fn cycle_starter(&mut self, delta: isize) {
        let starters: Vec<usize> = HEROES_50
            .iter()
            .enumerate()
            .filter_map(|(i, h)| h.starter_10.then_some(i))
            .collect();
        let pos = starters
            .iter()
            .position(|&idx| idx == self.hero_index)
            .unwrap_or(0);
        let next_pos = (pos as isize + delta).rem_euclid(starters.len() as isize) as usize;
        self.hero_index = starters[next_pos];
    }

    /// Push hero smoothly out of solid cylinders (towers/nexus/cliffs).
    /// Tall-grass bushes have `solid_radius == 0.0` (`SoftFoliage`) and NEVER block movement!
    pub fn resolve_collisions(&self, mut pos: Vec2, hero_r: f32) -> Vec2 {
        for _ in 0..3 {
            for col in &self.colliders {
                let dx = pos.x - col.center.x;
                let dz = pos.z - col.center.z;
                let min_d = hero_r + col.radius;
                let d2 = dx * dx + dz * dz;
                if d2 < min_d * min_d {
                    let d = d2.sqrt().max(1e-4);
                    let push = min_d - d;
                    pos.x += (dx / d) * push;
                    pos.z += (dz / d) * push;
                }
            }
        }
        pos
    }

    /// Camera `(eye, target, fovy)` for the active mode.
    /// Calibrated to LoL / Honor of Kings / Dota 2 proportions:
    /// `pitch = 52 deg`, mild wide-angle `fovy = 50 deg`, closer `R = 13.6m` ->
    /// hero occupies ~11-12% screen height, visible ground ~22.5m x 17.5m (16:9),
    /// mathematically guaranteeing NEVER 2 towers in 1 screen!
    pub fn camera_pose(&self) -> ([f32; 3], [f32; 3], f32) {
        match self.camera_mode {
            CameraMode::MobaPlay => {
                let tx = self.hero_pos.x;
                let ty = self.hero_y + 0.85;
                let tz = self.hero_pos.z;
                // R = 13.6m at 52 deg pitch: Y = 10.72m, Z = 8.37m
                ([tx, ty + 10.72, tz + 8.37], [tx, ty, tz], 50.0)
            }
            CameraMode::Overview => {
                ([-6.0, 94.0, 104.0], [0.0, 0.0, -3.0], 45.0)
            }
            CameraMode::HeroSelectStage => {
                // Dedicated scenic forest overlook beside the jade river looking NE toward Red Forge!
                let (px, pz) = HERO_SELECT_PEDESTAL;
                let py = terrain_y(px, pz) + 0.36;
                ([px - 4.0, py + 2.05, pz + 4.0], [px + 0.4, py + 1.05, pz - 0.4], 40.0)
            }
            CameraMode::RedForgeClose => {
                ([50.0, 22.0, -38.0], [70.0, 2.6, -70.0], 46.0)
            }
            CameraMode::BlueRadiantClose => {
                ([-46.0, 24.0, 56.0], [-71.0, 2.6, 71.0], 46.0)
            }
        }
    }
}
