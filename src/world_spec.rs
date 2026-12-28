//! Single Source of Truth for the 176m x 176m playable (+ 232m x 232m scenic)
//! Emerald Gorge MOBA battlefield calibrated to League of Legends / Honor of Kings / Dota 2:
//! - Southwest (Blue Side): Primal Ancient Forest Nature (`-X, +Z`)
//! - Northeast (Red Side): Matte Storybook Steam-Forge Industry (`+X, -Z`)
//! - Central diagonal jade river (`x == z`, width 12.5m)
//! - Three clean unobstructed 12.0m lanes (Top, Mid, Bot), +2.2m high-ground bases with 3 ramps each
//! - 18 symmetrical towers (9.2m range, 31m-38m inter-tower spacing -> NEVER 2 towers in 1 screen!)
//! - 22 symmetrical MOBA tall-grass stealth bushes (`SoftFoliage`, height 1.45..1.75m)

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const PLAYABLE_HALF: f32 = 88.0;
pub const SCENIC_HALF: f32 = 116.0;
pub const LANE_WIDTH: f32 = 12.0;
pub const RIVER_HALF_WIDTH: f32 = 6.25;
pub const WATER_SURFACE_Y: f32 = -0.18;
pub const RIVER_BED_Y: f32 = -0.92;
pub const HIGH_GROUND_Y: f32 = 2.20;
pub const TOWER_RANGE: f32 = 9.2;
pub const TOWER_COLLISION_R: f32 = 1.45;
pub const NEXUS_COLLISION_R: f32 = 2.60;
/// Dedicated scenic riverside forest overlook for the Live 3D Hero Select stage (completely off-lane!)
pub const HERO_SELECT_PEDESTAL: (f32, f32) = (-26.0, 2.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Team {
    Blue,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Top,
    Mid,
    Bot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BushBiome {
    BlueForest,
    RiverReed,
    RedDryReed,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec2 {
    pub x: f32,
    pub z: f32,
}

impl Vec2 {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.z)
    }

    pub fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.z - other.z)
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-5 {
            Self::new(self.x / len, self.z / len)
        } else {
            Self::new(0.0, 0.0)
        }
    }

    pub fn mirror(self) -> Self {
        Self::new(-self.x, -self.z)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StructureSpec {
    pub id: &'static str,
    pub team: Team,
    pub kind: StructureKind,
    pub pos: Vec2,
    pub radius: f32,
    pub range: f32,
    pub yaw: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureKind {
    Tower(Lane, u8), // tier 1=outer, 2=inner, 3=highground
    Nexus,
    Fountain,
    HealingWell,
}

#[derive(Clone, Copy, Debug)]
pub struct CampSpec {
    pub id: &'static str,
    pub team_side: Option<Team>,
    pub name: &'static str,
    pub pos: Vec2,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct BushZone {
    pub id: u8,
    pub center: Vec2,
    pub half_w: f32,
    pub half_d: f32,
    pub yaw: f32,
    pub biome: BushBiome,
}

impl BushZone {
    pub fn contains(&self, x: f32, z: f32) -> bool {
        let dx = x - self.center.x;
        let dz = z - self.center.z;
        let (s, c) = self.yaw.sin_cos();
        let lx = dx * c + dz * s;
        let lz = -dx * s + dz * c;
        let nx = lx / self.half_w;
        let nz = lz / self.half_d;
        nx * nx + nz * nz <= 1.05
    }

    pub fn weight(&self, x: f32, z: f32) -> f32 {
        let dx = x - self.center.x;
        let dz = z - self.center.z;
        let (s, c) = self.yaw.sin_cos();
        let lx = dx * c + dz * s;
        let lz = -dx * s + dz * c;
        let d = (lx / self.half_w).hypot(lz / self.half_d);
        1.0 - smoothstep(0.62, 1.08, d)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SolidCollider {
    pub center: Vec2,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetKind {
    // 31 Direct-Reuse Sid9017/element Tripo GLBs
    Elem01DolmenArch,
    Elem02LanternCairn,
    Elem03LanternShrine,
    Elem06CliffTree,
    Elem07MossyBoulder,
    Elem08DewBasin,
    Elem09StandingMonolith,
    Elem10FlagstoneSlab,
    Elem11RiverPebbles,
    Elem13CrackedSlab,
    Elem16GrassTuft,
    Elem17Wildflower,
    Elem18FernBush,
    Elem19LilyPad,
    Elem21MossVines,
    Elem23EarthCliff,
    Elem24WetFissure,
    Elem25CanopyTree,
    Elem27Waterwheel,
    Elem27WaterwheelForks,
    Elem40DryStoneStair,
    Elem41AlpinePine,
    Elem42CliffButtress,
    Elem43MossyLog,
    Elem44TimberBridge,
    Elem50CattailReeds,
    Elem53Silvergrass,
    Elem54CurvedWall,
    Elem55HedgeShrub,
    Elem56ChimePad,
    Elem63TrailStump,

    // 21 Milestone 1 Custom Tripo Slots
    Bb01BlueTower,
    Bb02BlueNexus,
    Bb03BlueFountain,
    Bb04BlueHighgroundGate,
    Rb01RedTower,
    Rb02RedNexus,
    Rb03RedForgeFountain,
    Rb04RedHighgroundGate,
    Re01RedBrickWall,
    Re02RedIronStair,
    Re03RedTrussBridge,
    Re04RedChimney,
    Re05RedSlagCliff,
    Re06RedPipeArch,
    Re07RedSlagBoulder,
    Re08RedGearScrap,
    Re09RedLampPost,
    Re10RedCharredTree,
    Re11RedDryReeds,
    Re12RedSteamVent,
    Pr01RedSteamValve,
}

impl AssetKind {
    pub const ALL_ELEMENT_REUSE: [AssetKind; 31] = [
        Self::Elem01DolmenArch,
        Self::Elem02LanternCairn,
        Self::Elem03LanternShrine,
        Self::Elem06CliffTree,
        Self::Elem07MossyBoulder,
        Self::Elem08DewBasin,
        Self::Elem09StandingMonolith,
        Self::Elem10FlagstoneSlab,
        Self::Elem11RiverPebbles,
        Self::Elem13CrackedSlab,
        Self::Elem16GrassTuft,
        Self::Elem17Wildflower,
        Self::Elem18FernBush,
        Self::Elem19LilyPad,
        Self::Elem21MossVines,
        Self::Elem23EarthCliff,
        Self::Elem24WetFissure,
        Self::Elem25CanopyTree,
        Self::Elem27Waterwheel,
        Self::Elem27WaterwheelForks,
        Self::Elem40DryStoneStair,
        Self::Elem41AlpinePine,
        Self::Elem42CliffButtress,
        Self::Elem43MossyLog,
        Self::Elem44TimberBridge,
        Self::Elem50CattailReeds,
        Self::Elem53Silvergrass,
        Self::Elem54CurvedWall,
        Self::Elem55HedgeShrub,
        Self::Elem56ChimePad,
        Self::Elem63TrailStump,
    ];

    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Elem01DolmenArch => "01_dolmen_stone_arch",
            Self::Elem02LanternCairn => "02_stone_lantern_cairn",
            Self::Elem03LanternShrine => "03_stone_lantern_shrine",
            Self::Elem06CliffTree => "06_gnarled_cliff_tree",
            Self::Elem07MossyBoulder => "07_mossy_boulder_hero",
            Self::Elem08DewBasin => "08_dew_stone_basin",
            Self::Elem09StandingMonolith => "09_standing_monolith",
            Self::Elem10FlagstoneSlab => "10_flagstone_slab",
            Self::Elem11RiverPebbles => "11_river_pebble_cluster",
            Self::Elem13CrackedSlab => "13_cracked_weather_slab",
            Self::Elem16GrassTuft => "16_meadow_grass_tuft",
            Self::Elem17Wildflower => "17_wildflower_cluster",
            Self::Elem18FernBush => "18_fern_understory_bush",
            Self::Elem19LilyPad => "19_lily_pad_duckweed",
            Self::Elem21MossVines => "21_moss_cushion_vines",
            Self::Elem23EarthCliff => "23_earth_cliff_bank_module",
            Self::Elem24WetFissure => "24_wet_fissure_seepage_rock",
            Self::Elem25CanopyTree => "25_ancient_canopy_tree",
            Self::Elem27Waterwheel => "27_wooden_waterwheel_mill",
            Self::Elem27WaterwheelForks => "27_wooden_waterwheel_mill_forks",
            Self::Elem40DryStoneStair => "40_dry_stone_stair_flight",
            Self::Elem41AlpinePine => "41_evergreen_alpine_pine",
            Self::Elem42CliffButtress => "42_layered_cliff_buttress",
            Self::Elem43MossyLog => "43_shortcut_mossy_log",
            Self::Elem44TimberBridge => "44_saddle_timber_bridge",
            Self::Elem50CattailReeds => "50_creek_cattail_reeds",
            Self::Elem53Silvergrass => "53_silvergrass_plume_clump",
            Self::Elem54CurvedWall => "54_ruin_curved_wall_segment",
            Self::Elem55HedgeShrub => "55_dense_hedge_shrub_border",
            Self::Elem56ChimePad => "56_pentatonic_chime_pad",
            Self::Elem63TrailStump => "63_trailside_stump",
            Self::Bb01BlueTower => "bb01_blue_tower_obelisk",
            Self::Bb02BlueNexus => "bb02_blue_nexus_monolith",
            Self::Bb03BlueFountain => "bb03_blue_fountain_shrine",
            Self::Bb04BlueHighgroundGate => "bb04_blue_highground_gate",
            Self::Rb01RedTower => "rb01_red_tower_steam",
            Self::Rb02RedNexus => "rb02_red_nexus_furnace",
            Self::Rb03RedForgeFountain => "rb03_red_forge_fountain",
            Self::Rb04RedHighgroundGate => "rb04_red_highground_gate",
            Self::Re01RedBrickWall => "re01_red_brick_wall_segment",
            Self::Re02RedIronStair => "re02_red_iron_stair_ramp",
            Self::Re03RedTrussBridge => "re03_red_truss_river_bridge",
            Self::Re04RedChimney => "re04_red_steam_chimney_tower",
            Self::Re05RedSlagCliff => "re05_red_slag_cliff_buttress",
            Self::Re06RedPipeArch => "re06_red_iron_pipe_arch",
            Self::Re07RedSlagBoulder => "re07_red_coal_slag_boulder",
            Self::Re08RedGearScrap => "re08_red_gear_scrap_pile",
            Self::Re09RedLampPost => "re09_red_furnace_lamp_post",
            Self::Re10RedCharredTree => "re10_red_charred_ironwood_tree",
            Self::Re11RedDryReeds => "re11_red_dry_reed_bush",
            Self::Re12RedSteamVent => "re12_red_steam_vent_grate",
            Self::Pr01RedSteamValve => "pr01_red_steam_healing_valve",
        }
    }

    pub fn mat_class(self) -> i32 {
        match self {
            Self::Elem16GrassTuft
            | Self::Elem17Wildflower
            | Self::Elem18FernBush
            | Self::Elem19LilyPad
            | Self::Elem21MossVines
            | Self::Elem25CanopyTree
            | Self::Elem41AlpinePine
            | Self::Elem50CattailReeds
            | Self::Elem53Silvergrass
            | Self::Elem55HedgeShrub
            | Self::Re10RedCharredTree
            | Self::Re11RedDryReeds => 2,
            Self::Elem06CliffTree
            | Self::Elem27Waterwheel
            | Self::Elem27WaterwheelForks
            | Self::Elem43MossyLog
            | Self::Elem44TimberBridge
            | Self::Elem63TrailStump => 1,
            _ => 0,
        }
    }

    pub fn is_soft_foliage(self) -> bool {
        matches!(
            self,
            Self::Elem16GrassTuft
                | Self::Elem17Wildflower
                | Self::Elem18FernBush
                | Self::Elem19LilyPad
                | Self::Elem21MossVines
                | Self::Elem50CattailReeds
                | Self::Elem53Silvergrass
                | Self::Elem55HedgeShrub
                | Self::Re11RedDryReeds
                | Self::Re12RedSteamVent
                | Self::Elem10FlagstoneSlab
                | Self::Elem11RiverPebbles
                | Self::Elem13CrackedSlab
                | Self::Elem56ChimePad
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PropPlacement {
    pub kind: AssetKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub scale: [f32; 3],
    pub tint: [f32; 3],
    pub floating: bool,
    pub solid_radius: f32,
    pub spin_speed: f32,
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn hash2(x: f32, z: f32) -> f32 {
    let h = (x * 127.1 + z * 311.7).sin() * 43_758.547;
    h - h.floor()
}

pub fn vnoise(x: f32, z: f32) -> f32 {
    let ix = x.floor();
    let iz = z.floor();
    let fx = x - ix;
    let fz = z - iz;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash2(ix, iz);
    let b = hash2(ix + 1.0, iz);
    let c = hash2(ix, iz + 1.0);
    let d = hash2(ix + 1.0, iz + 1.0);
    (a + (b - a) * ux) * (1.0 - uz) + (c + (d - c) * ux) * uz
}

pub fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let abx = b.x - a.x;
    let abz = b.z - a.z;
    let apx = p.x - a.x;
    let apz = p.z - a.z;
    let denom = abx * abx + abz * abz;
    let t = if denom > 1e-6 {
        ((apx * abx + apz * abz) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = a.x + abx * t;
    let cz = a.z + abz * t;
    (p.x - cx).hypot(p.z - cz)
}

/// `0.0` = Southwest Blue Primal Nature, `1.0` = Northeast Red Steam-Forge Industry.
pub fn biome_industry(x: f32, z: f32) -> f32 {
    let diag = (x - z) * std::f32::consts::FRAC_1_SQRT_2;
    let warp = (vnoise(x * 0.045 + 4.1, z * 0.045 - 2.3) - 0.5) * 5.0;
    smoothstep(-9.0, 9.0, diag + warp)
}

pub fn river_center_dist(x: f32, z: f32) -> f32 {
    let along = (x + z) * std::f32::consts::FRAC_1_SQRT_2;
    let meander = (along * 0.05).sin() * 2.6;
    ((x - z) * std::f32::consts::FRAC_1_SQRT_2 - meander).abs()
}

pub fn river_depth(x: f32, z: f32) -> f32 {
    let d = river_center_dist(x, z);
    let nw_pit = (x + 32.0).hypot(z + 32.0);
    let se_pit = (x - 32.0).hypot(z - 32.0);
    let pit_expand = (1.0 - smoothstep(5.0, 12.5, nw_pit.min(se_pit))) * 3.2;
    let half_w = RIVER_HALF_WIDTH + pit_expand;
    if d >= half_w + 1.5 {
        return 0.0;
    }
    let bank = 1.0 - smoothstep(half_w - 2.4, half_w + 1.3, d);
    let mid_ford = 1.0 - smoothstep(2.5, 8.5, (x + z).abs() * std::f32::consts::FRAC_1_SQRT_2);
    let max_d = (WATER_SURFACE_Y - RIVER_BED_Y) * (1.0 - 0.42 * mid_ford);
    bank * max_d
}

/// High-ground factor in `[0, 1]` for SW Blue & NE Red bases (exact point symmetry).
pub fn high_ground_factor(x: f32, z: f32) -> f32 {
    let corner_metric = (-x + z).abs();
    let in_base_quad = (x <= 10.0 && z >= -10.0) || (x >= -10.0 && z <= 10.0);
    if !in_base_quad || corner_metric < 92.0 {
        return 0.0;
    }
    let ax = x.abs();
    let az = z.abs();
    let mid_ramp = (ax - az).abs() < 7.5;
    let side_ramp = (ax - 75.0).abs() < 7.5 || (az - 75.0).abs() < 7.5;
    if mid_ramp || side_ramp {
        smoothstep(94.0, 114.0, corner_metric)
    } else {
        smoothstep(103.0, 109.0, corner_metric)
    }
}

/// `0.0..1.0` paved road/lane/base plaza factor (grass does not grow on lanes).
pub fn lane_road_factor(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);
    let half = LANE_WIDTH * 0.5;
    let d_mid = seg_dist(p, Vec2::new(-76.0, 76.0), Vec2::new(76.0, -76.0));
    let d_top_w = seg_dist(p, Vec2::new(-75.0, 56.0), Vec2::new(-75.0, -75.0));
    let d_top_n = seg_dist(p, Vec2::new(-75.0, -75.0), Vec2::new(56.0, -75.0));
    let d_bot_s = seg_dist(p, Vec2::new(-56.0, 75.0), Vec2::new(75.0, 75.0));
    let d_bot_e = seg_dist(p, Vec2::new(75.0, 75.0), Vec2::new(75.0, -56.0));

    // Jungle paths (6.4m wide)
    let d_j1 = seg_dist(p, Vec2::new(-75.0, 8.0), Vec2::new(-40.0, 8.0));
    let d_j2 = seg_dist(p, Vec2::new(-40.0, 8.0), Vec2::new(-23.0, 23.0));
    let d_j3 = seg_dist(p, Vec2::new(-8.0, 40.0), Vec2::new(-8.0, 75.0));
    let d_j4 = seg_dist(p, Vec2::new(-8.0, 40.0), Vec2::new(-23.0, 23.0));
    let d_j5 = seg_dist(p, Vec2::new(75.0, -8.0), Vec2::new(40.0, -8.0));
    let d_j6 = seg_dist(p, Vec2::new(40.0, -8.0), Vec2::new(23.0, -23.0));
    let d_j7 = seg_dist(p, Vec2::new(8.0, -40.0), Vec2::new(8.0, -75.0));
    let d_j8 = seg_dist(p, Vec2::new(8.0, -40.0), Vec2::new(23.0, -23.0));

    let main_d = d_mid.min(d_top_w).min(d_top_n).min(d_bot_s).min(d_bot_e);
    let jungle_d = d_j1
        .min(d_j2)
        .min(d_j3)
        .min(d_j4)
        .min(d_j5)
        .min(d_j6)
        .min(d_j7)
        .min(d_j8);

    let main_w = 1.0 - smoothstep(half - 1.3, half + 1.5, main_d);
    let jungle_w = 1.0 - smoothstep(2.4, 4.0, jungle_d);

    let blue_plaza = 1.0 - smoothstep(20.0, 27.0, p.distance(Vec2::new(-74.0, 74.0)));
    let red_plaza = 1.0 - smoothstep(20.0, 27.0, p.distance(Vec2::new(74.0, -74.0)));

    let mut camp_w: f32 = 0.0;
    for c in MERC_CAMPS {
        camp_w = camp_w.max(1.0 - smoothstep(c.radius - 1.4, c.radius + 1.6, p.distance(c.pos)));
    }

    main_w
        .max(jungle_w * 0.82)
        .max(blue_plaza)
        .max(red_plaza)
        .max(camp_w * 0.88)
}

pub fn terrain_y(x: f32, z: f32) -> f32 {
    let hg = high_ground_factor(x, z) * HIGH_GROUND_Y;
    let r_depth = river_depth(x, z);
    let river_carve = if r_depth > 0.0 {
        -(r_depth + 0.18) * (1.0 - high_ground_factor(x, z))
    } else {
        0.0
    };

    let edge = x.abs().max(z.abs());
    let rim = if edge > PLAYABLE_HALF - 2.0 {
        let t = smoothstep(PLAYABLE_HALF - 2.0, SCENIC_HALF - 3.0, edge);
        let ang = z.atan2(x);
        let peak = 0.65 + 0.35 * ((ang * 5.0).sin() * 0.5 + 0.5);
        let gorge = 1.0 - 0.65 * (1.0 - smoothstep(7.0, 18.0, river_center_dist(x, z)));
        t * (9.5 + 5.5 * peak) * gorge
    } else {
        0.0
    };

    let road = lane_road_factor(x, z);
    let micro = if road < 0.8 && r_depth == 0.0 && edge < PLAYABLE_HALF {
        let sx = x.abs();
        let sz = z.abs();
        let wave = ((sx * 0.09).sin() * (sz * 0.09).cos()) * 0.14;
        wave * (1.0 - road) * (1.0 - high_ground_factor(x, z))
    } else {
        0.0
    };

    hg + river_carve + rim + micro
}

pub fn terrain_normal(x: f32, z: f32) -> [f32; 3] {
    let eps = 0.4;
    let hl = terrain_y(x - eps, z);
    let hr = terrain_y(x + eps, z);
    let hd = terrain_y(x, z - eps);
    let hu = terrain_y(x, z + eps);
    let nx = hl - hr;
    let ny = 2.0 * eps;
    let nz = hd - hu;
    let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
    [nx / len, ny / len, nz / len]
}

/// 18 Symmetrical Towers spaced 31m–38m apart (NEVER 2 towers in 1 MOBA screen!),
/// plus 2 Nexuses, 2 Fountains, and 6 Healing Wells tucked cleanly beside the lane behind Tier-1 towers.
pub fn structures() -> Vec<StructureSpec> {
    let mut out = Vec::with_capacity(28);

    // Blue 9 Towers (exact LoL/HoK spacing ratios scaled to 176m x 176m; >= 26.5m between ANY two towers!)
    let blue_towers: [(Lane, u8, Vec2); 9] = [
        // Top (West edge, x = -75): spacing 36m (T1->T2) and 33m (T2->T3)
        (Lane::Top, 1, Vec2::new(-75.0, -28.0)),
        (Lane::Top, 2, Vec2::new(-75.0, 8.0)),
        (Lane::Top, 3, Vec2::new(-75.0, 41.0)),
        // Mid (Diagonal SW): spacing 32.5m (T1->T2), 31.1m (T2->T3), 59.4m across river (BT1<->RT1)
        (Lane::Mid, 1, Vec2::new(-21.0, 21.0)),
        (Lane::Mid, 2, Vec2::new(-44.0, 44.0)),
        (Lane::Mid, 3, Vec2::new(-66.0, 66.0)),
        // Bot (South edge, z = +75): spacing 36m (T1->T2) and 33m (T2->T3)
        (Lane::Bot, 1, Vec2::new(28.0, 75.0)),
        (Lane::Bot, 2, Vec2::new(-8.0, 75.0)),
        (Lane::Bot, 3, Vec2::new(-41.0, 75.0)),
    ];

    for (idx, (lane, tier, pos)) in blue_towers.into_iter().enumerate() {
        let yaw = match lane {
            Lane::Top => 0.0,
            Lane::Mid => -FRAC_PI_4,
            Lane::Bot => -FRAC_PI_2,
        };
        let b_id: &'static str = match idx {
            0 => "BT_TOP_1",
            1 => "BT_TOP_2",
            2 => "BT_TOP_3",
            3 => "BT_MID_1",
            4 => "BT_MID_2",
            5 => "BT_MID_3",
            6 => "BT_BOT_1",
            7 => "BT_BOT_2",
            _ => "BT_BOT_3",
        };
        let r_id: &'static str = match idx {
            0 => "RT_BOT_1",
            1 => "RT_BOT_2",
            2 => "RT_BOT_3",
            3 => "RT_MID_1",
            4 => "RT_MID_2",
            5 => "RT_MID_3",
            6 => "RT_TOP_1",
            7 => "RT_TOP_2",
            _ => "RT_TOP_3",
        };
        let r_lane = match lane {
            Lane::Top => Lane::Bot,
            Lane::Mid => Lane::Mid,
            Lane::Bot => Lane::Top,
        };
        out.push(StructureSpec {
            id: b_id,
            team: Team::Blue,
            kind: StructureKind::Tower(lane, tier),
            pos,
            radius: TOWER_COLLISION_R,
            range: TOWER_RANGE,
            yaw,
        });
        out.push(StructureSpec {
            id: r_id,
            team: Team::Red,
            kind: StructureKind::Tower(r_lane, tier),
            pos: pos.mirror(),
            radius: TOWER_COLLISION_R,
            range: TOWER_RANGE,
            yaw: yaw + PI,
        });
    }

    // 2 Nexuses
    out.push(StructureSpec {
        id: "BLUE_NEXUS",
        team: Team::Blue,
        kind: StructureKind::Nexus,
        pos: Vec2::new(-76.5, 76.5),
        radius: NEXUS_COLLISION_R,
        range: 9.8,
        yaw: -FRAC_PI_4,
    });
    out.push(StructureSpec {
        id: "RED_NEXUS",
        team: Team::Red,
        kind: StructureKind::Nexus,
        pos: Vec2::new(76.5, -76.5),
        radius: NEXUS_COLLISION_R,
        range: 9.8,
        yaw: 3.0 * FRAC_PI_4,
    });

    // 2 Fountains
    out.push(StructureSpec {
        id: "BLUE_FOUNTAIN",
        team: Team::Blue,
        kind: StructureKind::Fountain,
        pos: Vec2::new(-84.5, 84.5),
        radius: 3.4,
        range: 0.0,
        yaw: -FRAC_PI_4,
    });
    out.push(StructureSpec {
        id: "RED_FOUNTAIN",
        team: Team::Red,
        kind: StructureKind::Fountain,
        pos: Vec2::new(84.5, -84.5),
        radius: 3.4,
        range: 0.0,
        yaw: 3.0 * FRAC_PI_4,
    });

    // 6 Healing Wells neatly tucked on the safe inner verge behind Tier-1 towers (never blocking mid-road!)
    let blue_wells = [
        ("BW_TOP", Vec2::new(-68.0, -17.5)),
        ("BW_MID", Vec2::new(-32.5, 27.5)),
        ("BW_BOT", Vec2::new(17.5, 68.0)),
    ];
    for (id, pos) in blue_wells {
        let r_id = match id {
            "BW_TOP" => "RW_BOT",
            "BW_MID" => "RW_MID",
            _ => "RW_TOP",
        };
        out.push(StructureSpec {
            id,
            team: Team::Blue,
            kind: StructureKind::HealingWell,
            pos,
            radius: 1.0,
            range: 0.0,
            yaw: 0.0,
        });
        out.push(StructureSpec {
            id: r_id,
            team: Team::Red,
            kind: StructureKind::HealingWell,
            pos: pos.mirror(),
            radius: 1.0,
            range: 0.0,
            yaw: PI,
        });
    }

    out
}

pub const MERC_CAMPS: [CampSpec; 6] = [
    CampSpec {
        id: "BLUE_STAG_CAMP",
        team_side: Some(Team::Blue),
        name: "苍林水灵鹿营地",
        pos: Vec2::new(-41.0, 8.0),
        radius: 6.0,
    },
    CampSpec {
        id: "BLUE_TREANT_CAMP",
        team_side: Some(Team::Blue),
        name: "盘根古树灵营地",
        pos: Vec2::new(-8.0, 41.0),
        radius: 6.0,
    },
    CampSpec {
        id: "RED_HOUND_CAMP",
        team_side: Some(Team::Red),
        name: "发条齿轮猎犬营地",
        pos: Vec2::new(41.0, -8.0),
        radius: 6.0,
    },
    CampSpec {
        id: "RED_GOLEM_CAMP",
        team_side: Some(Team::Red),
        name: "锅炉重甲巨像营地",
        pos: Vec2::new(8.0, -41.0),
        radius: 6.0,
    },
    CampSpec {
        id: "NW_TORTOISE_BOSS",
        team_side: None,
        name: "西北河道古龟巨灵坑",
        pos: Vec2::new(-32.0, -32.0),
        radius: 7.5,
    },
    CampSpec {
        id: "SE_MECHTURTLE_BOSS",
        team_side: None,
        name: "东南河道机甲龟坑",
        pos: Vec2::new(32.0, 32.0),
        radius: 7.5,
    },
];

/// 22 Exact Point-Symmetric MOBA Tall-Grass Stealth Bushes on dry land flanking all 3 lanes & jungle!
pub fn bush_zones() -> [BushZone; 22] {
    let half: [(Vec2, f32, f32, f32, BushBiome); 11] = [
        // 1. Mid-lane river flanking twin bush (dry bank right beside mid crossing)
        (Vec2::new(-18.5, -2.0), 4.6, 2.2, -FRAC_PI_4, BushBiome::RiverReed),
        // 2-4. Top lane West stretch (3 bushes: lane duo + tri-bush)
        (Vec2::new(-82.5, 4.0), 2.1, 5.2, 0.0, BushBiome::BlueForest),
        (Vec2::new(-82.5, -34.0), 2.1, 5.2, 0.0, BushBiome::BlueForest),
        (Vec2::new(-62.0, -32.0), 4.0, 2.2, 0.25, BushBiome::BlueForest),
        // 5-7. Top lane North stretch (3 bushes: lane duo + tri-bush)
        (Vec2::new(-34.0, -82.5), 5.2, 2.1, 0.0, BushBiome::RedDryReed),
        (Vec2::new(4.0, -82.5), 5.2, 2.1, 0.0, BushBiome::RedDryReed),
        (Vec2::new(-32.0, -62.0), 2.2, 4.0, -0.25, BushBiome::RedDryReed),
        // 8-9. River bank & jungle entrance ambush bushes overlooking NW Boss Pit
        (Vec2::new(-38.0, -14.0), 3.8, 2.1, FRAC_PI_4, BushBiome::RiverReed),
        (Vec2::new(-48.0, -14.0), 3.6, 2.1, 0.3, BushBiome::BlueForest),
        // 10-11. Blue jungle mercenary camp ambush bushes
        (Vec2::new(-31.0, 14.0), 3.6, 2.0, -0.35, BushBiome::BlueForest),
        (Vec2::new(-14.0, 50.0), 3.6, 2.0, 0.25, BushBiome::BlueForest),
    ];

    let mut out = [BushZone {
        id: 0,
        center: Vec2::new(0.0, 0.0),
        half_w: 1.0,
        half_d: 1.0,
        yaw: 0.0,
        biome: BushBiome::BlueForest,
    }; 22];

    for (i, (center, half_w, half_d, yaw, biome)) in half.into_iter().enumerate() {
        out[i * 2] = BushZone {
            id: (i * 2) as u8,
            center,
            half_w,
            half_d,
            yaw,
            biome,
        };
        let mirror_biome = match biome {
            BushBiome::BlueForest => BushBiome::RedDryReed,
            BushBiome::RedDryReed => BushBiome::BlueForest,
            BushBiome::RiverReed => BushBiome::RiverReed,
        };
        out[i * 2 + 1] = BushZone {
            id: (i * 2 + 1) as u8,
            center: center.mirror(),
            half_w,
            half_d,
            yaw,
            biome: mirror_biome,
        };
    }
    out
}

pub fn bush_at(x: f32, z: f32) -> Option<u8> {
    for b in bush_zones() {
        if b.contains(x, z) {
            return Some(b.id);
        }
    }
    None
}

pub fn bush_weight_at(x: f32, z: f32) -> (f32, BushBiome) {
    let mut best = 0.0f32;
    let mut best_biome = BushBiome::BlueForest;
    for b in bush_zones() {
        let w = b.weight(x, z);
        if w > best {
            best = w;
            best_biome = b.biome;
        }
    }
    (best, best_biome)
}

/// `0.0..1.0` worn earth / structure-pad mask shared by both terrain shader & instanced meadow
/// (always `0.0` inside the 22 MOBA stealth bushes so tall grass stays dense right to its rim).
pub fn road_wear_at(x: f32, z: f32) -> f32 {
    let (bw, _) = bush_weight_at(x, z);
    if bw > 0.08 {
        return 0.0;
    }
    let mut w = lane_road_factor(x, z);
    // Keep structure pads (towers, nexus, fountains, wells) cleanly cleared around their stone base
    for s in structures() {
        let d = (x - s.pos.x).hypot(z - s.pos.z);
        let clear = 1.0 - smoothstep(s.radius + 0.5, s.radius + 2.0, d);
        w = w.max(clear);
    }
    // Keep river bridge approaches & timber decks clear of grass blades
    let d_nw_br = (x + 50.0).hypot(z + 50.0);
    let d_se_br = (x - 50.0).hypot(z - 50.0);
    w = w.max(1.0 - smoothstep(4.5, 7.0, d_nw_br.min(d_se_br)));
    w
}

pub fn grass_height_at(x: f32, z: f32) -> f32 {
    if x.abs() > PLAYABLE_HALF + 10.0 || z.abs() > PLAYABLE_HALF + 10.0 {
        return 0.0;
    }
    if river_depth(x, z) > 0.02 {
        return 0.0;
    }
    let (bw, _) = bush_weight_at(x, z);
    if bw > 0.05 {
        let var = 0.90 + 0.20 * vnoise(x * 0.7, z * 0.7);
        return (1.58 * bw * var).clamp(0.55, 1.75);
    }
    let n = terrain_normal(x, z);
    if n[1] < 0.78 {
        return 0.0;
    }
    let road = road_wear_at(x, z);
    if road > 0.92 {
        return 0.0;
    }
    let patch = 0.78 + 0.44 * vnoise(x * 0.11 + 3.0, z * 0.11 - 2.0);
    // Keep ankle-to-knee lush meadow right up to the organic ragged road border (like `element/meadow.rs`)
    (0.46 * patch * (1.0 - smoothstep(0.55, 0.92, road))).clamp(0.0, 0.66)
}

/// Deterministic, clutter-free MOBA scene prop manifest:
/// Every placed asset serves real MOBA readability, architecture, or scenic framing
/// (ZERO random lane debris, ZERO chime discs on the battlefield — the Hero Select pedestal
/// is rendered dynamically ONLY in `CameraMode::HeroSelectStage`!).
pub fn build_scene_props() -> Vec<PropPlacement> {
    let mut props = Vec::with_capacity(240);

    let put = |props: &mut Vec<PropPlacement>,
               kind: AssetKind,
               x: f32,
               z: f32,
               yaw: f32,
               scale: [f32; 3],
               solid_radius: f32| {
        let y = terrain_y(x, z);
        props.push(PropPlacement {
            kind,
            x,
            y,
            z,
            yaw,
            scale,
            tint: [1.0, 1.0, 1.0],
            floating: false,
            solid_radius,
            spin_speed: 0.0,
        });
    };

    // 1. Structures: 18 Symmetrical Towers + 2 Nexuses + 2 Fountains + 6 Healing Wells
    for s in structures() {
        let kind = match (s.team, s.kind) {
            (Team::Blue, StructureKind::Tower(_, _)) => AssetKind::Bb01BlueTower,
            (Team::Red, StructureKind::Tower(_, _)) => AssetKind::Rb01RedTower,
            (Team::Blue, StructureKind::Nexus) => AssetKind::Bb02BlueNexus,
            (Team::Red, StructureKind::Nexus) => AssetKind::Rb02RedNexus,
            (Team::Blue, StructureKind::Fountain) => AssetKind::Bb03BlueFountain,
            (Team::Red, StructureKind::Fountain) => AssetKind::Rb03RedForgeFountain,
            (Team::Blue, StructureKind::HealingWell) => AssetKind::Elem08DewBasin,
            (Team::Red, StructureKind::HealingWell) => AssetKind::Pr01RedSteamValve,
        };
        let sc = if matches!(s.kind, StructureKind::HealingWell) {
            [1.05, 1.05, 1.05]
        } else {
            [1.0, 1.0, 1.0]
        };
        put(&mut props, kind, s.pos.x, s.pos.z, s.yaw, sc, s.radius);
    }

    // 2. High-Ground Ramps (3 Blue reused 40_dry_stone_stair_flight + BB04 gates; 3 Red RE02 + RB04)
    let blue_ramps = [
        (Vec2::new(-75.0, 32.0), Vec2::new(-75.0, 36.0), 0.0),
        (Vec2::new(-53.5, 53.5), Vec2::new(-56.5, 56.5), -FRAC_PI_4),
        (Vec2::new(-32.0, 75.0), Vec2::new(-36.0, 75.0), -FRAC_PI_2),
    ];
    for (p, gp, yaw) in blue_ramps {
        put(&mut props, AssetKind::Elem40DryStoneStair, p.x, p.z, yaw, [1.45, 1.28, 1.65], 0.0);
        put(&mut props, AssetKind::Bb04BlueHighgroundGate, gp.x, gp.z, yaw, [1.32, 1.1, 1.0], 0.0);
        let rp = p.mirror();
        let rgp = gp.mirror();
        put(&mut props, AssetKind::Re02RedIronStair, rp.x, rp.z, yaw + PI, [1.45, 1.28, 1.65], 0.0);
        put(&mut props, AssetKind::Rb04RedHighgroundGate, rgp.x, rgp.z, yaw + PI, [1.32, 1.1, 1.0], 0.0);
    }

    // 3. High-Ground Perimeter Walls (Blue reused 54_ruin_curved_wall_segment vs Red RE01)
    let blue_walls = [
        (Vec2::new(-67.0, 42.0), -0.78),
        (Vec2::new(-62.0, 47.0), -0.78),
        (Vec2::new(-47.0, 62.0), -0.78),
        (Vec2::new(-42.0, 67.0), -0.78),
    ];
    for (p, yaw) in blue_walls {
        put(&mut props, AssetKind::Elem54CurvedWall, p.x, p.z, yaw, [1.35, 1.75, 1.25], 1.5);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re01RedBrickWall, rp.x, rp.z, yaw + PI, [1.35, 1.75, 1.25], 1.5);
    }

    // 4. River Bridges (Blue NW reused 44_saddle_timber_bridge; Red SE RE03 iron truss)
    put(&mut props, AssetKind::Elem44TimberBridge, -50.0, -50.0, -FRAC_PI_4, [1.25, 1.05, 1.32], 0.0);
    put(&mut props, AssetKind::Re03RedTrussBridge, 50.0, 50.0, -FRAC_PI_4, [1.25, 1.05, 1.32], 0.0);

    // 5. Spinning Riverbank Waterwheel Landmark (reused element 27_wooden_waterwheel_mill + forks!)
    let (wx, wz) = (-16.0, -23.0);
    props.push(PropPlacement {
        kind: AssetKind::Elem27Waterwheel,
        x: wx,
        y: WATER_SURFACE_Y + 0.58,
        z: wz,
        yaw: -FRAC_PI_4,
        scale: [1.55, 1.55, 1.55],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 1.2,
        spin_speed: 0.72,
    });
    props.push(PropPlacement {
        kind: AssetKind::Elem27WaterwheelForks,
        x: wx,
        y: WATER_SURFACE_Y - 0.16,
        z: wz,
        yaw: -FRAC_PI_4,
        scale: [1.55, 1.55, 1.55],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });

    // 6. Jungle Dividing Cliff Walls (Blue reused 42_layered_cliff_buttress vs Red RE05)
    let blue_cliffs = [
        (Vec2::new(-54.0, -4.0), 0.3, 1.55),
        (Vec2::new(-48.0, -10.0), 1.1, 1.45),
        (Vec2::new(-30.0, 12.0), -0.4, 1.40),
        (Vec2::new(-55.0, 24.0), 0.7, 1.55),
        (Vec2::new(-24.0, 48.0), -0.6, 1.45),
        (Vec2::new(6.0, 54.0), 0.2, 1.55),
        (Vec2::new(12.0, 48.0), 1.4, 1.40),
        (Vec2::new(-4.0, 26.0), 0.9, 1.35),
        (Vec2::new(-54.0, -40.0), 0.5, 1.50),
        (Vec2::new(40.0, 54.0), -0.5, 1.50),
    ];
    for (p, yaw, sc) in blue_cliffs {
        put(&mut props, AssetKind::Elem42CliffButtress, p.x, p.z, yaw, [sc, sc * 1.18, sc], 2.1 * sc);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re05RedSlagCliff, rp.x, rp.z, yaw + PI, [sc, sc * 1.18, sc], 2.1 * sc);
    }

    // 7. Jungle Entrance Arches (Blue reused 01_dolmen_stone_arch vs Red RE06 pipe arch)
    let blue_arches = [
        (Vec2::new(-60.0, 8.0), FRAC_PI_2),
        (Vec2::new(-8.0, 60.0), 0.0),
    ];
    for (p, yaw) in blue_arches {
        put(&mut props, AssetKind::Elem01DolmenArch, p.x, p.z, yaw, [1.55, 1.55, 1.45], 0.0);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re06RedPipeArch, rp.x, rp.z, yaw + PI, [1.55, 1.55, 1.45], 0.0);
    }

    // 8. Blue Forest Canopy Trees & Pines vs Red Charred Ironwood Trees & Chimneys (framing jungle, well off-lane!)
    let blue_trees = [
        (Vec2::new(-62.0, 22.0), AssetKind::Elem25CanopyTree, 1.45),
        (Vec2::new(-46.0, 24.0), AssetKind::Elem25CanopyTree, 1.35),
        (Vec2::new(-32.0, 56.0), AssetKind::Elem25CanopyTree, 1.45),
        (Vec2::new(-18.0, 12.0), AssetKind::Elem25CanopyTree, 1.20),
        (Vec2::new(-60.0, -14.0), AssetKind::Elem25CanopyTree, 1.40),
        (Vec2::new(-52.0, -44.0), AssetKind::Elem41AlpinePine, 1.35),
        (Vec2::new(-40.0, -54.0), AssetKind::Elem41AlpinePine, 1.40),
        (Vec2::new(-86.0, 52.0), AssetKind::Elem25CanopyTree, 1.55),
        (Vec2::new(-52.0, 86.0), AssetKind::Elem25CanopyTree, 1.55),
        (Vec2::new(-88.0, -6.0), AssetKind::Elem41AlpinePine, 1.50),
        (Vec2::new(6.0, 88.0), AssetKind::Elem41AlpinePine, 1.50),
        (Vec2::new(-66.0, 88.0), AssetKind::Elem06CliffTree, 1.45),
        (Vec2::new(-88.0, 66.0), AssetKind::Elem06CliffTree, 1.45),
        (Vec2::new(-20.0, 34.0), AssetKind::Elem25CanopyTree, 1.30),
        (Vec2::new(-36.0, 34.0), AssetKind::Elem41AlpinePine, 1.30),
        (Vec2::new(-28.0, -5.0), AssetKind::Elem25CanopyTree, 1.35),
        (Vec2::new(-22.0, 8.0), AssetKind::Elem41AlpinePine, 1.25),
    ];
    for (idx, (p, kind, sc)) in blue_trees.into_iter().enumerate() {
        let yaw = idx as f32 * 1.37;
        put(&mut props, kind, p.x, p.z, yaw, [sc, sc, sc], 1.3);
        let rp = p.mirror();
        let red_kind = if idx % 3 == 0 {
            AssetKind::Re04RedChimney
        } else {
            AssetKind::Re10RedCharredTree
        };
        put(&mut props, red_kind, rp.x, rp.z, yaw + PI, [sc, sc, sc], 1.3);
    }

    // 9. Base Entrance Lanterns (02 cairn, 03 shrine) vs Red Furnace Lamps (RE09) — strictly at high-ground gateposts!
    let lantern_pts = [
        (Vec2::new(-66.5, 56.5), AssetKind::Elem02LanternCairn),
        (Vec2::new(-56.5, 66.5), AssetKind::Elem03LanternShrine),
        (Vec2::new(-66.5, -12.0), AssetKind::Elem02LanternCairn),
        (Vec2::new(12.0, 66.5), AssetKind::Elem03LanternShrine),
    ];
    for (idx, (p, kind)) in lantern_pts.into_iter().enumerate() {
        put(&mut props, kind, p.x, p.z, idx as f32 * 0.9, [1.2, 1.2, 1.2], 0.45);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re09RedLampPost, rp.x, rp.z, idx as f32 * 0.9 + PI, [1.2, 1.2, 1.2], 0.45);
    }

    // 10. Deep-Jungle Mossy Boulders (07) vs Red Slag / Gear Scrap (RE07/RE08) — never near lane shoulders!
    for (i, p) in [
        Vec2::new(-38.0, -4.0),
        Vec2::new(-22.0, 42.0),
        Vec2::new(-64.0, 14.0),
        Vec2::new(-14.0, 64.0),
        Vec2::new(-44.0, -24.0),
    ]
    .into_iter()
    .enumerate()
    {
        let sc = 1.15 + (i % 3) as f32 * 0.22;
        put(&mut props, AssetKind::Elem07MossyBoulder, p.x, p.z, i as f32 * 1.2, [sc, sc, sc], 0.95 * sc);
        let rp = p.mirror();
        let rkind = if i % 2 == 0 {
            AssetKind::Re07RedSlagBoulder
        } else {
            AssetKind::Re08RedGearScrap
        };
        put(&mut props, rkind, rp.x, rp.z, i as f32 * 1.2 + PI, [sc, sc, sc], 0.95 * sc);
    }

    // 11. Outer Perimeter Cliff Backdrops (24 wet fissure behind Blue Fountain, 23 earth cliffs at borders)
    put(&mut props, AssetKind::Elem24WetFissure, -88.0, 88.0, -FRAC_PI_4, [2.4, 2.5, 2.2], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -90.0, 34.0, FRAC_PI_2, [2.5, 2.2, 2.0], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -34.0, 90.0, 0.0, [2.5, 2.2, 2.0], 0.0);

    // 12. Riverbank Pebbles (11), Floating Lily Pads (19), and Shoreline Cattail Reeds (50) along the Jade River
    for k in -5..=5 {
        let t = k as f32 * 13.5;
        if t.abs() > 7.5 {
            props.push(PropPlacement {
                kind: AssetKind::Elem19LilyPad,
                x: t + 2.6,
                y: WATER_SURFACE_Y + 0.02,
                z: t - 2.4,
                yaw: k as f32 * 1.1,
                scale: [1.55, 1.0, 1.55],
                tint: [1.0, 1.0, 1.0],
                floating: true,
                solid_radius: 0.0,
                spin_speed: 0.0,
            });
            put(&mut props, AssetKind::Elem11RiverPebbles, t - 6.2, t + 5.8, k as f32, [1.65, 1.35, 1.65], 0.0);
            if k % 2 == 0 {
                let rx = t - 5.4;
                let rz = t + 5.2;
                let rk = if t < 0.0 {
                    AssetKind::Elem50CattailReeds
                } else {
                    AssetKind::Re11RedDryReeds
                };
                put(&mut props, rk, rx, rz, k as f32 * 0.7, [0.95, 0.90, 0.95], 0.0);
            }
        }
    }

    // 22 MOBA Tall-Grass Stealth Bushes are grown organically by the 330 blades/m² instanced meadow
    // (`render/meadow.rs`) so every single stalk bends and parts smoothly around heroes with zero stiff clutter!

    props
}

pub fn solid_colliders(props: &[PropPlacement]) -> Vec<SolidCollider> {
    props
        .iter()
        .filter(|p| p.solid_radius > 0.05 && !p.kind.is_soft_foliage())
        .map(|p| SolidCollider {
            center: Vec2::new(p.x, p.z),
            radius: p.solid_radius,
        })
        .collect()
}
