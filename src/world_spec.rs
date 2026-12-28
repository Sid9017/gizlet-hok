//! Single Source of Truth for the `176m x 176m` playable (+ `232m x 232m` scenic)
//! Dota 2-inspired Emerald Gorge MOBA battlefield:
//! - Three real elevation tiers:
//!   1. Sunken Diagonal River Gorge (`WATER_SURFACE_Y = -1.65m`, `RIVER_BED_Y = -2.45m`)
//!      with sculpted rocky cliff banks, carved stone stair ramps, and drifting river mist
//!   2. Main Lanes & Forest Terraces (`Y = 0.0m`) with narrower meandering organic lanes (`7.4m`)
//!      and wide multi-layer feathered dirt -> mossy soil -> calm sage-olive pasture transitions
//!   3. Elevated High-Ground Bases (`HIGH_GROUND_Y = +2.35m`) with 3 broad stair ramps each
//! - Southwest (Blue): Mature Radiant Primal Forest (olive-sage turf, pines, autumn accent oaks, mossy stone)
//! - Northeast (Red): Atmospheric Steam-Forge Industry (ash-clay earth, dry steppe grass, brick walls, furnace braziers)
//! - 18 symmetrical towers (never 2 towers in 1 MOBA screen!) + 22 tall-grass MOBA stealth bushes

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI};

pub const PLAYABLE_HALF: f32 = 88.0;
pub const SCENIC_HALF: f32 = 116.0;
/// Calibrated Style D / Dota 2 organic lane core width (narrow, framed by a wide 3.6m feathered grass verge).
pub const LANE_WIDTH: f32 = 6.6;
pub const RIVER_HALF_WIDTH: f32 = 6.6;
/// Sunken Dota 2 river elevation (`-1.65m` below lane terrace!) for real high-ground vs river drama.
pub const WATER_SURFACE_Y: f32 = -1.65;
pub const RIVER_BED_Y: f32 = -2.48;
pub const HIGH_GROUND_Y: f32 = 2.35;
pub const TOWER_RANGE: f32 = 9.2;
pub const TOWER_COLLISION_R: f32 = 1.45;
pub const NEXUS_COLLISION_R: f32 = 2.60;
/// Scenic forest terrace overlooking the sunken river for Live 3D Hero Select (never placed on battlefield).
pub const HERO_SELECT_PEDESTAL: (f32, f32) = (-26.0, 4.0);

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
    Tower(Lane, u8),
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
        1.0 - smoothstep(0.58, 1.08, d)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SolidCollider {
    pub center: Vec2,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetKind {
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

/// `0.0` = Southwest Blue Radiant Primal Forest, `1.0` = Northeast Red Steam-Forge Industry.
pub fn biome_industry(x: f32, z: f32) -> f32 {
    let diag = (x - z) * FRAC_1_SQRT_2;
    let warp = (vnoise(x * 0.045 + 4.1, z * 0.045 - 2.3) - 0.5) * 5.0;
    smoothstep(-8.0, 8.0, diag + warp)
}

/// Signed-magnitude distance to the meandering central diagonal river axis (`x == z`).
pub fn river_center_dist(x: f32, z: f32) -> f32 {
    let along = (x + z) * FRAC_1_SQRT_2;
    let meander = (along * 0.048).sin() * 2.4 + (along * 0.13).cos() * 0.65;
    ((x - z) * FRAC_1_SQRT_2 - meander).abs()
}

/// Width of the water surface at `(x, z)` including the NW & SE Boss Pit alcoves.
pub fn river_half_width_at(x: f32, z: f32) -> f32 {
    let nw_pit = (x + 32.0).hypot(z + 32.0);
    let se_pit = (x - 32.0).hypot(z - 32.0);
    let pit_expand = (1.0 - smoothstep(5.5, 13.0, nw_pit.min(se_pit))) * 3.0;
    let bank_wobble = (vnoise(x * 0.14 + 1.9, z * 0.14 - 3.3) - 0.5) * 1.4;
    RIVER_HALF_WIDTH + pit_expand + bank_wobble
}

/// Smooth `[0..1]` mask marking the walkable stairways descending from `Y=0` into the sunken river:
/// Mid crossing (`along ≈ 0`), NW & SE jungle/boss approaches (`along ≈ ±45m`), and outer river crossings (`±72m`).
pub fn river_stair_mask(x: f32, z: f32) -> f32 {
    let along = (x + z) * FRAC_1_SQRT_2;
    let mid = 1.0 - smoothstep(3.8, 7.6, along.abs());
    let pit = 1.0 - smoothstep(4.2, 8.2, (along.abs() - 45.2).abs());
    let outer = 1.0 - smoothstep(4.2, 8.2, (along.abs() - 72.0).abs());
    mid.max(pit).max(outer)
}

/// True water depth below `WATER_SURFACE_Y` (`> 0` where river water exists, smoothly reaching `0.0` at shoreline).
pub fn river_depth(x: f32, z: f32) -> f32 {
    let y = terrain_y(x, z);
    (WATER_SURFACE_Y - y).max(0.0)
}

/// High-ground factor in `[0, 1]` for SW Blue & NE Red elevated fortress bases (`+2.35m`).
pub fn high_ground_factor(x: f32, z: f32) -> f32 {
    let corner_metric = (-x + z).abs();
    let in_base_quad = (x <= 10.0 && z >= -10.0) || (x >= -10.0 && z <= 10.0);
    if !in_base_quad || corner_metric < 92.0 {
        return 0.0;
    }
    let ax = x.abs();
    let az = z.abs();
    let mid_ramp = (ax - az).abs() < 6.8;
    let side_ramp = (ax - 75.0).abs() < 6.8 || (az - 75.0).abs() < 6.8;
    if mid_ramp || side_ramp {
        smoothstep(94.0, 114.0, corner_metric)
    } else {
        smoothstep(103.0, 109.0, corner_metric)
    }
}

/// Narrower, organic meandering Dota 2 lane & jungle dirt-track mask (`0.0..1.0`)
/// with a wide feathered shoulder (`~3.4m`) so dirt clouds gradually into olive pasture — never a harsh cut!
pub fn lane_road_factor(x: f32, z: f32) -> f32 {
    // Organic subtle path meander so lanes feel hand-carved instead of geometric ruler bands
    let wx = (vnoise(x * 0.065 + 2.1, z * 0.065 - 1.7) - 0.5) * 2.2;
    let wz = (vnoise(x * 0.065 - 4.3, z * 0.065 + 3.1) - 0.5) * 2.2;
    let p = Vec2::new(x + wx * 0.55, z + wz * 0.55);

    let half = LANE_WIDTH * 0.5;
    let d_mid = seg_dist(p, Vec2::new(-76.0, 76.0), Vec2::new(76.0, -76.0));
    let d_top_w = seg_dist(p, Vec2::new(-75.0, 56.0), Vec2::new(-75.0, -75.0));
    let d_top_n = seg_dist(p, Vec2::new(-75.0, -75.0), Vec2::new(56.0, -75.0));
    let d_bot_s = seg_dist(p, Vec2::new(-56.0, 75.0), Vec2::new(75.0, 75.0));
    let d_bot_e = seg_dist(p, Vec2::new(75.0, 75.0), Vec2::new(75.0, -56.0));

    // Subtle narrow winding Dota 2 jungle footpaths (`~3.8m` wide)
    let d_j1 = seg_dist(p, Vec2::new(-75.0, 8.0), Vec2::new(-41.0, 8.0));
    let d_j2 = seg_dist(p, Vec2::new(-41.0, 8.0), Vec2::new(-21.0, 21.0));
    let d_j3 = seg_dist(p, Vec2::new(-8.0, 41.0), Vec2::new(-8.0, 75.0));
    let d_j4 = seg_dist(p, Vec2::new(-8.0, 41.0), Vec2::new(-21.0, 21.0));
    let d_j5 = seg_dist(p, Vec2::new(75.0, -8.0), Vec2::new(41.0, -8.0));
    let d_j6 = seg_dist(p, Vec2::new(41.0, -8.0), Vec2::new(21.0, -21.0));
    let d_j7 = seg_dist(p, Vec2::new(8.0, -41.0), Vec2::new(8.0, -75.0));
    let d_j8 = seg_dist(p, Vec2::new(8.0, -41.0), Vec2::new(21.0, -21.0));

    let main_d = d_mid.min(d_top_w).min(d_top_n).min(d_bot_s).min(d_bot_e);
    let jungle_d = d_j1
        .min(d_j2)
        .min(d_j3)
        .min(d_j4)
        .min(d_j5)
        .min(d_j6)
        .min(d_j7)
        .min(d_j8);

    // Wide soft shoulder feathering (`half - 1.2` to `half + 2.6` = 3.8m feathered transition!)
    let main_w = 1.0 - smoothstep(half - 1.2, half + 2.6, main_d);
    let jungle_w = 1.0 - smoothstep(1.4, 4.2, jungle_d);

    let blue_ancient = 1.0 - smoothstep(4.8, 8.2, p.distance(Vec2::new(-76.5, 76.5)));
    let blue_fountain = 1.0 - smoothstep(4.8, 8.2, p.distance(Vec2::new(-84.5, 84.5)));
    let red_ancient = 1.0 - smoothstep(4.8, 8.2, p.distance(Vec2::new(76.5, -76.5)));
    let red_fountain = 1.0 - smoothstep(4.8, 8.2, p.distance(Vec2::new(84.5, -84.5)));
    // Dota 2 base garden spokes connecting all 3 high-ground gates cleanly to the Ancient & Fountain
    // (leaving the Radiant base courtyard lush green meadow, just like `dota2_radiant_base.jpg`!)
    let d_b_top = seg_dist(p, Vec2::new(-75.0, 41.0), Vec2::new(-76.5, 76.5));
    let d_b_bot = seg_dist(p, Vec2::new(-41.0, 75.0), Vec2::new(-76.5, 76.5));
    let d_b_fnt = seg_dist(p, Vec2::new(-76.5, 76.5), Vec2::new(-84.5, 84.5));
    let d_r_top = seg_dist(p, Vec2::new(41.0, -75.0), Vec2::new(76.5, -76.5));
    let d_r_bot = seg_dist(p, Vec2::new(75.0, -41.0), Vec2::new(76.5, -76.5));
    let d_r_fnt = seg_dist(p, Vec2::new(76.5, -76.5), Vec2::new(84.5, -84.5));
    let spoke_d = d_b_top.min(d_b_bot).min(d_b_fnt).min(d_r_top).min(d_r_bot).min(d_r_fnt);
    let spoke_w = 1.0 - smoothstep(2.2, 5.2, spoke_d);

    let mut camp_w: f32 = 0.0;
    for c in MERC_CAMPS {
        camp_w = camp_w.max(1.0 - smoothstep(c.radius - 2.2, c.radius + 1.6, p.distance(c.pos)));
    }

    main_w
        .max(jungle_w * 0.76)
        .max(spoke_w * 0.92)
        .max(blue_ancient)
        .max(blue_fountain)
        .max(red_ancient)
        .max(red_fountain)
        .max(camp_w * 0.80)
}

/// Unified terrain heightfield with Dota 2's iconic `-1.65m` sunken river valley,
/// sculpted river cliffs vs gentle stone stair crossings, and `+2.35m` elevated bases.
pub fn terrain_y(x: f32, z: f32) -> f32 {
    let hg = high_ground_factor(x, z) * HIGH_GROUND_Y;

    // 1. Sunken Diagonal River Gorge (`0.0m` terrace -> `-1.65m` waterline -> `-2.48m` riverbed)
    let d_river = river_center_dist(x, z);
    let half_w = river_half_width_at(x, z);
    let stair = river_stair_mask(x, z);
    // Steep sculpted cliff bank (`3.6m` run) normally; broad gentle stone stairs (`10.4m` run) at crossings!
    let bank_outer = half_w + 3.6 + stair * 6.8;
    let river_carve = if d_river < bank_outer + 0.5 {
        // From outer terrace (`0.0`) smoothly down to waterline (`-1.65m`)
        let gorge_t = 1.0 - smoothstep(half_w - 0.6, bank_outer, d_river);
        // Inside the waterline, smoothly carve shallow pebble banks down to `-2.48m` channel floor
        let bed_t = 1.0 - smoothstep(half_w - 3.6, half_w + 0.35, d_river);
        let mid_ford_lift = 1.0 - smoothstep(2.5, 7.5, ((x + z) * FRAC_1_SQRT_2).abs());
        let channel_depth = (WATER_SURFACE_Y - RIVER_BED_Y) * (1.0 - 0.34 * mid_ford_lift);
        let carve = gorge_t * (-WATER_SURFACE_Y) + bed_t * channel_depth;
        -carve * (1.0 - high_ground_factor(x, z))
    } else {
        0.0
    };

    // 2. Outer Scenic Gorge Mountains beyond `PLAYABLE_HALF`
    let edge = x.abs().max(z.abs());
    let rim = if edge > PLAYABLE_HALF - 2.0 {
        let t = smoothstep(PLAYABLE_HALF - 2.0, SCENIC_HALF - 3.0, edge);
        let ang = z.atan2(x);
        let peak = 0.65 + 0.35 * ((ang * 5.0).sin() * 0.5 + 0.5);
        let gorge = 1.0 - 0.65 * (1.0 - smoothstep(7.0, 18.0, d_river));
        t * (10.5 + 6.0 * peak) * gorge
    } else {
        0.0
    };

    // 3. Subtle rolling forest undulations off-lane
    let road = lane_road_factor(x, z);
    let micro = if road < 0.7 && d_river > bank_outer && edge < PLAYABLE_HALF {
        let sx = x.abs();
        let sz = z.abs();
        let wave = ((sx * 0.085).sin() * (sz * 0.085).cos()) * 0.22;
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

/// 18 Symmetrical Towers spaced 31m–36m apart (NEVER 2 towers in 1 MOBA screen!),
/// plus 2 Nexuses, 2 Fountains, and 6 Healing Wells tucked cleanly beside Tier-1 inner verges.
pub fn structures() -> Vec<StructureSpec> {
    let mut out = Vec::with_capacity(28);

    let blue_towers: [(Lane, u8, Vec2); 9] = [
        (Lane::Top, 1, Vec2::new(-75.0, -28.0)),
        (Lane::Top, 2, Vec2::new(-75.0, 8.0)),
        (Lane::Top, 3, Vec2::new(-75.0, 41.0)),
        (Lane::Mid, 1, Vec2::new(-21.0, 21.0)),
        (Lane::Mid, 2, Vec2::new(-44.0, 44.0)),
        (Lane::Mid, 3, Vec2::new(-66.0, 66.0)),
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

    let blue_wells = [
        ("BW_TOP", Vec2::new(-68.5, -21.5)),
        ("BW_MID", Vec2::new(-29.5, 25.5)),
        ("BW_BOT", Vec2::new(21.5, 68.5)),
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

/// 22 Exact Point-Symmetric MOBA Tall-Grass Stealth Bushes perched on dry level ground overlooking lanes & river!
pub fn bush_zones() -> [BushZone; 22] {
    let half: [(Vec2, f32, f32, f32, BushBiome); 11] = [
        // 1. Mid-lane high-bank ambush bush overlooking the sunken river stairs
        (Vec2::new(-21.5, -1.5), 4.4, 2.2, -FRAC_PI_4, BushBiome::RiverReed),
        // 2-4. Top lane West stretch
        (Vec2::new(-82.5, 4.0), 2.1, 5.0, 0.0, BushBiome::BlueForest),
        (Vec2::new(-82.5, -34.0), 2.1, 5.0, 0.0, BushBiome::BlueForest),
        (Vec2::new(-62.0, -32.0), 4.0, 2.2, 0.25, BushBiome::BlueForest),
        // 5-7. Top lane North stretch
        (Vec2::new(-34.0, -82.5), 5.0, 2.1, 0.0, BushBiome::RedDryReed),
        (Vec2::new(4.0, -82.5), 5.0, 2.1, 0.0, BushBiome::RedDryReed),
        (Vec2::new(-32.0, -62.0), 2.2, 4.0, -0.25, BushBiome::RedDryReed),
        // 8-9. High-ground terrace bushes overlooking NW River Boss Pit
        (Vec2::new(-43.0, -14.0), 3.8, 2.1, FRAC_PI_4, BushBiome::RiverReed),
        (Vec2::new(-53.0, -14.0), 3.6, 2.1, 0.3, BushBiome::BlueForest),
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

/// Worn earth / structure-pad mask (`0..1`) shared by terrain shader & feathered instanced pasture.
pub fn road_wear_at(x: f32, z: f32) -> f32 {
    let (bw, _) = bush_weight_at(x, z);
    if bw > 0.08 {
        return 0.0;
    }
    let mut w = lane_road_factor(x, z);
    for s in structures() {
        let d = (x - s.pos.x).hypot(z - s.pos.z);
        let clear = 1.0 - smoothstep(s.radius + 0.4, s.radius + 2.4, d);
        w = w.max(clear);
    }
    let d_nw_br = (x + 50.0).hypot(z + 50.0);
    let d_se_br = (x - 50.0).hypot(z - 50.0);
    w = w.max(1.0 - smoothstep(4.0, 6.8, d_nw_br.min(d_se_br)));
    w
}

/// Calm Dota 2 short pasture (`0.15..0.28m`) outside bushes + tall `1.35..1.68m` stealth grass inside the 22 bushes!
pub fn grass_height_at(x: f32, z: f32) -> f32 {
    if x.abs() > PLAYABLE_HALF + 10.0 || z.abs() > PLAYABLE_HALF + 10.0 {
        return 0.0;
    }
    if terrain_y(x, z) < WATER_SURFACE_Y + 0.45 {
        return 0.0;
    }
    let (bw, _) = bush_weight_at(x, z);
    if bw > 0.05 {
        let var = 0.90 + 0.20 * vnoise(x * 0.7, z * 0.7);
        return (1.55 * bw * var).clamp(0.55, 1.72);
    }
    let n = terrain_normal(x, z);
    if n[1] < 0.80 {
        return 0.0;
    }
    let road = road_wear_at(x, z);
    if road > 0.88 {
        return 0.0;
    }
    let patch = 0.78 + 0.42 * vnoise(x * 0.13 + 3.0, z * 0.13 - 2.0);
    // Calm short Dota 2 meadow turf (`16-28cm`) that feathers gracefully to zero across the wide road shoulder!
    (0.24 * patch * (1.0 - smoothstep(0.22, 0.84, road))).clamp(0.0, 0.34)
}

/// Warm glowing lantern / brazier world positions for local flickering firelight in shaders (`Dota 2` torch pools!).
pub fn lantern_lights() -> Vec<[f32; 3]> {
    let pts = [
        // Mid river stairway braziers (Blue & Red sides!)
        Vec2::new(-14.5, 6.0),
        Vec2::new(-6.0, 14.5),
        Vec2::new(14.5, -6.0),
        Vec2::new(6.0, -14.5),
        // High-ground ramp gate braziers
        Vec2::new(-63.5, 52.5),
        Vec2::new(-52.5, 63.5),
        Vec2::new(63.5, -52.5),
        Vec2::new(52.5, -63.5),
    ];
    pts.into_iter()
        .map(|p| [p.x, terrain_y(p.x, p.z) + 1.45, p.z])
        .collect()
}

/// Dota 2-inspired clutter-free MOBA scene prop manifest:
/// - Sunken river stairways, weathered stone retaining curbs, mossy cliff ledges & river boulders
/// - Multi-tone forest canopy clusters (deep pines + olive oaks + warm autumn amber accents!)
/// - Warm glowing stairway braziers/lanterns & clean unobstructed 7.4m lanes
/// - ZERO chime discs on the battlefield (`HeroSelectStage` renders its pedestal dynamically!)
pub fn build_scene_props() -> Vec<PropPlacement> {
    let mut props = Vec::with_capacity(280);

    let put_tinted = |props: &mut Vec<PropPlacement>,
                      kind: AssetKind,
                      x: f32,
                      z: f32,
                      yaw: f32,
                      scale: [f32; 3],
                      tint: [f32; 3],
                      solid_radius: f32| {
        let y = terrain_y(x, z);
        props.push(PropPlacement {
            kind,
            x,
            y,
            z,
            yaw,
            scale,
            tint,
            floating: false,
            solid_radius,
            spin_speed: 0.0,
        });
    };

    let put = |props: &mut Vec<PropPlacement>,
               kind: AssetKind,
               x: f32,
               z: f32,
               yaw: f32,
               scale: [f32; 3],
               solid_radius: f32| {
        put_tinted(props, kind, x, z, yaw, scale, [1.0, 1.0, 1.0], solid_radius);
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
        put(&mut props, kind, s.pos.x, s.pos.z, s.yaw, [1.0, 1.0, 1.0], s.radius);
    }

    // 2. Dota 2 Mid-Lane & Jungle Sunken River Stairways + Retaining Curb Walls!
    // `40_dry_stone_stair_flight` ascends toward local `-Z`, so `yaw = 3*PI/4` climbs SW (`-X, +Z`) out of the sunken river!
    props.push(PropPlacement {
        kind: AssetKind::Elem40DryStoneStair,
        x: -9.6,
        y: terrain_y(-9.6, 9.6) - 0.36,
        z: 9.6,
        yaw: 3.0 * FRAC_PI_4,
        scale: [1.35, 0.72, 2.05],
        tint: [0.95, 0.96, 0.92],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });
    props.push(PropPlacement {
        kind: AssetKind::Re02RedIronStair,
        x: 9.6,
        y: terrain_y(9.6, -9.6) - 0.36,
        z: -9.6,
        yaw: -FRAC_PI_4,
        scale: [1.35, 0.56, 1.35],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });

    // Weathered curved retaining walls capping the high-ground riverbank ledges flanking the Mid stairs!
    let river_bank_walls = [
        (Vec2::new(-14.5, 3.2), -FRAC_PI_4),
        (Vec2::new(-3.2, 14.5), -FRAC_PI_4),
        (Vec2::new(-22.5, -7.0), -FRAC_PI_4),
        (Vec2::new(7.0, 22.5), -FRAC_PI_4),
    ];
    for (p, yaw) in river_bank_walls {
        put_tinted(&mut props, AssetKind::Elem54CurvedWall, p.x, p.z, yaw, [1.25, 1.10, 1.05], [0.92, 0.94, 0.90], 1.1);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re01RedBrickWall, rp.x, rp.z, yaw + PI, [1.25, 1.10, 1.05], 1.1);
    }

    // 3. High-Ground Base Ramps & Perimeter Walls (+2.35m elevation)
    // `bb04` / `rb04` are sculpted bastion gate pillars with glowing braziers placed as left/right flanking pairs!
    let blue_ramps = [
        (Vec2::new(-75.0, 32.0), Vec2::new(-79.2, 36.0), Vec2::new(-70.8, 36.0), 0.0),
        (Vec2::new(-53.5, 53.5), Vec2::new(-59.5, 53.5), Vec2::new(-53.5, 59.5), -FRAC_PI_4),
        (Vec2::new(-32.0, 75.0), Vec2::new(-36.0, 79.2), Vec2::new(-36.0, 70.8), -FRAC_PI_2),
    ];
    for (p, gp_l, gp_r, yaw) in blue_ramps {
        // `40_dry_stone_stair_flight` ascends toward local `-Z` -> rotate by `yaw + PI` so steps climb UP into the base!
        put(&mut props, AssetKind::Elem40DryStoneStair, p.x, p.z, yaw + PI, [1.38, 1.12, 1.65], 0.0);
        put(&mut props, AssetKind::Bb04BlueHighgroundGate, gp_l.x, gp_l.z, yaw, [1.0, 1.0, 1.0], 0.9);
        put(&mut props, AssetKind::Bb04BlueHighgroundGate, gp_r.x, gp_r.z, yaw, [1.0, 1.0, 1.0], 0.9);
        let rp = p.mirror();
        let rgp_l = gp_l.mirror();
        let rgp_r = gp_r.mirror();
        put(&mut props, AssetKind::Re02RedIronStair, rp.x, rp.z, yaw, [1.38, 0.78, 1.25], 0.0);
        put(&mut props, AssetKind::Rb04RedHighgroundGate, rgp_l.x, rgp_l.z, yaw + PI, [1.0, 1.0, 1.0], 0.9);
        put(&mut props, AssetKind::Rb04RedHighgroundGate, rgp_r.x, rgp_r.z, yaw + PI, [1.0, 1.0, 1.0], 0.9);
    }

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

    // 4. Outer River Bridges spanning the sunken gorge
    props.push(PropPlacement {
        kind: AssetKind::Elem44TimberBridge,
        x: -50.0,
        y: WATER_SURFACE_Y + 0.55,
        z: -50.0,
        yaw: -FRAC_PI_4,
        scale: [1.30, 1.12, 1.40],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });
    props.push(PropPlacement {
        kind: AssetKind::Re03RedTrussBridge,
        x: 50.0,
        y: WATER_SURFACE_Y + 0.55,
        z: 50.0,
        yaw: -FRAC_PI_4,
        scale: [1.30, 1.12, 1.40],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });

    // 5. Spinning Riverbank Waterwheel Landmark in the sunken NW river gorge
    let (wx, wz) = (-18.0, -25.0);
    props.push(PropPlacement {
        kind: AssetKind::Elem27Waterwheel,
        x: wx,
        y: WATER_SURFACE_Y + 0.62,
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
        y: WATER_SURFACE_Y - 0.14,
        z: wz,
        yaw: -FRAC_PI_4,
        scale: [1.55, 1.55, 1.55],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });

    // 6. Jungle Dividing Cliff Walls & Sunken Riverbank Rock Outcrops
    let blue_cliffs = [
        (Vec2::new(-54.0, -4.0), 0.3, 1.55),
        (Vec2::new(-48.0, -10.0), 1.1, 1.45),
        (Vec2::new(-32.0, 11.0), -0.4, 1.38),
        (Vec2::new(-55.0, 24.0), 0.7, 1.55),
        (Vec2::new(-24.0, 48.0), -0.6, 1.45),
        (Vec2::new(6.0, 54.0), 0.2, 1.55),
        (Vec2::new(12.0, 48.0), 1.4, 1.40),
        (Vec2::new(-12.0, 32.0), 0.9, 1.35),
        (Vec2::new(-54.0, -40.0), 0.5, 1.50),
        (Vec2::new(40.0, 54.0), -0.5, 1.50),
    ];
    for (p, yaw, sc) in blue_cliffs {
        put_tinted(&mut props, AssetKind::Elem42CliffButtress, p.x, p.z, yaw, [sc, sc * 1.12, sc], [0.88, 0.92, 0.88], 2.1 * sc);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re05RedSlagCliff, rp.x, rp.z, yaw + PI, [sc, sc * 1.12, sc], 2.1 * sc);
    }

    // 7. Jungle Entrance Stone/Pipe Arches
    for (p, yaw) in [(Vec2::new(-60.0, 8.0), FRAC_PI_2), (Vec2::new(-8.0, 60.0), 0.0)] {
        put(&mut props, AssetKind::Elem01DolmenArch, p.x, p.z, yaw, [1.50, 1.50, 1.40], 0.0);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re06RedPipeArch, rp.x, rp.z, yaw + PI, [1.50, 1.50, 1.40], 0.0);
    }

    // 8. Dota 2 Multi-Tone Forest Clusters (deep evergreen pines + muted olive oaks + warm autumn amber accent trees!)
    let deep_pine: [f32; 3] = [0.76, 0.88, 0.78];
    let olive_oak: [f32; 3] = [0.86, 0.92, 0.74];
    let autumn_amber: [f32; 3] = [1.26, 0.86, 0.44];
    let pale_blossom: [f32; 3] = [1.14, 1.06, 1.08];

    let blue_trees: [(Vec2, AssetKind, f32, [f32; 3]); 24] = [
        // Mid-riverbank framing cluster (just like Dota 2 Radiant mid-river cliffs!)
        (Vec2::new(-17.0, 8.0), AssetKind::Elem41AlpinePine, 1.38, deep_pine),
        (Vec2::new(-19.5, 5.5), AssetKind::Elem25CanopyTree, 1.24, autumn_amber),
        (Vec2::new(-15.5, 11.2), AssetKind::Elem41AlpinePine, 1.12, deep_pine),
        (Vec2::new(-10.5, 19.5), AssetKind::Elem25CanopyTree, 1.26, olive_oak),
        (Vec2::new(-7.8, 22.0), AssetKind::Elem41AlpinePine, 1.32, deep_pine),
        (Vec2::new(-24.5, 14.5), AssetKind::Elem25CanopyTree, 1.18, pale_blossom),
        // Mid-to-jungle framing
        (Vec2::new(-28.0, 29.0), AssetKind::Elem41AlpinePine, 1.40, deep_pine),
        (Vec2::new(-31.0, 26.5), AssetKind::Elem25CanopyTree, 1.22, autumn_amber),
        (Vec2::new(-20.0, 35.0), AssetKind::Elem25CanopyTree, 1.30, olive_oak),
        (Vec2::new(-36.5, 34.0), AssetKind::Elem41AlpinePine, 1.35, deep_pine),
        // Deep Blue jungle & Top/Bot tree lines
        (Vec2::new(-62.0, 22.0), AssetKind::Elem25CanopyTree, 1.45, olive_oak),
        (Vec2::new(-59.0, 19.5), AssetKind::Elem41AlpinePine, 1.32, deep_pine),
        (Vec2::new(-46.0, 24.0), AssetKind::Elem25CanopyTree, 1.32, autumn_amber),
        (Vec2::new(-32.0, 56.0), AssetKind::Elem25CanopyTree, 1.45, olive_oak),
        (Vec2::new(-60.0, -14.0), AssetKind::Elem25CanopyTree, 1.38, olive_oak),
        (Vec2::new(-52.0, -44.0), AssetKind::Elem41AlpinePine, 1.35, deep_pine),
        (Vec2::new(-40.0, -54.0), AssetKind::Elem41AlpinePine, 1.40, deep_pine),
        (Vec2::new(-86.0, 52.0), AssetKind::Elem25CanopyTree, 1.55, olive_oak),
        (Vec2::new(-52.0, 86.0), AssetKind::Elem25CanopyTree, 1.55, autumn_amber),
        (Vec2::new(-88.0, -6.0), AssetKind::Elem41AlpinePine, 1.50, deep_pine),
        (Vec2::new(6.0, 88.0), AssetKind::Elem41AlpinePine, 1.50, deep_pine),
        (Vec2::new(-66.0, 88.0), AssetKind::Elem06CliffTree, 1.45, olive_oak),
        (Vec2::new(-88.0, 66.0), AssetKind::Elem06CliffTree, 1.45, olive_oak),
        (Vec2::new(-29.0, -6.0), AssetKind::Elem41AlpinePine, 1.38, deep_pine),
    ];
    for (idx, (p, kind, sc, tint)) in blue_trees.into_iter().enumerate() {
        let yaw = idx as f32 * 1.37;
        put_tinted(&mut props, kind, p.x, p.z, yaw, [sc, sc, sc], tint, 1.15);
        let rp = p.mirror();
        let red_kind = if idx % 4 == 0 {
            AssetKind::Re04RedChimney
        } else {
            AssetKind::Re10RedCharredTree
        };
        put(&mut props, red_kind, rp.x, rp.z, yaw + PI, [sc, sc, sc], 1.15);
    }

    // 9. Warm Glowing River Stairway & High-Ground Braziers/Lanterns (matching `lantern_lights()`)
    let lantern_pts = [
        (Vec2::new(-14.5, 6.0), AssetKind::Elem02LanternCairn),
        (Vec2::new(-6.0, 14.5), AssetKind::Elem03LanternShrine),
        (Vec2::new(-63.5, 52.5), AssetKind::Elem02LanternCairn),
        (Vec2::new(-52.5, 63.5), AssetKind::Elem03LanternShrine),
    ];
    for (idx, (p, kind)) in lantern_pts.into_iter().enumerate() {
        put(&mut props, kind, p.x, p.z, idx as f32 * 0.9, [1.22, 1.22, 1.22], 0.45);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re09RedLampPost, rp.x, rp.z, idx as f32 * 0.9 + PI, [1.22, 1.22, 1.22], 0.45);
    }

    // 10. Sculpted Riverbank Mossy Boulders anchoring the sunken cliff shore (breaks up bank silhouette organically!)
    let bank_boulders = [
        (Vec2::new(-12.5, 1.5), 1.35),
        (Vec2::new(-1.5, 12.5), 1.25),
        (Vec2::new(-21.0, -10.0), 1.45),
        (Vec2::new(10.0, 21.0), 1.40),
        (Vec2::new(-38.0, -4.0), 1.25),
        (Vec2::new(-22.0, 42.0), 1.20),
        (Vec2::new(-64.0, 14.0), 1.35),
        (Vec2::new(-14.0, 64.0), 1.35),
    ];
    for (i, (p, sc)) in bank_boulders.into_iter().enumerate() {
        put_tinted(&mut props, AssetKind::Elem07MossyBoulder, p.x, p.z, i as f32 * 1.2, [sc, sc * 0.85, sc], [0.88, 0.92, 0.88], 0.85 * sc);
        let rp = p.mirror();
        let rtint = if i % 2 == 0 {
            [1.0, 1.0, 1.0]
        } else {
            [0.86, 0.82, 0.80]
        };
        put_tinted(&mut props, AssetKind::Re07RedSlagBoulder, rp.x, rp.z, i as f32 * 1.2 + PI, [sc, sc * 0.85, sc], rtint, 0.85 * sc);
    }

    // 11. Outer Perimeter Cliff Backdrops
    put(&mut props, AssetKind::Elem24WetFissure, -88.0, 88.0, -FRAC_PI_4, [2.4, 2.5, 2.2], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -90.0, 34.0, FRAC_PI_2, [2.5, 2.2, 2.0], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -34.0, 90.0, 0.0, [2.5, 2.2, 2.0], 0.0);

    // 12. Submerged River Shoreline Pebbles (11), Floating Lily Pads (19), and Shoreline Reeds (50)
    for k in -6..=6 {
        let t = k as f32 * 11.5;
        if t.abs() > 6.5 {
            props.push(PropPlacement {
                kind: AssetKind::Elem19LilyPad,
                x: t + 2.8,
                y: WATER_SURFACE_Y + 0.02,
                z: t - 2.6,
                yaw: k as f32 * 1.1,
                scale: [1.45, 1.0, 1.45],
                tint: [0.85, 0.92, 0.82],
                floating: true,
                solid_radius: 0.0,
                spin_speed: 0.0,
            });
            // Wet pebble clusters hugging the shallow waterline edge (`d ≈ 6.2m`)
            let px = t - 4.4;
            let pz = t + 4.4;
            props.push(PropPlacement {
                kind: AssetKind::Elem11RiverPebbles,
                x: px,
                y: terrain_y(px, pz) - 0.04,
                z: pz,
                yaw: k as f32 * 0.9,
                scale: [1.85, 1.35, 1.85],
                tint: [0.76, 0.80, 0.78],
                floating: true,
                solid_radius: 0.0,
                spin_speed: 0.0,
            });
            if k % 2 == 0 {
                let rx = t - 5.2;
                let rz = t + 5.2;
                let rtint = if t < 0.0 {
                    [0.86, 0.90, 0.82]
                } else {
                    [1.12, 0.90, 0.62]
                };
                props.push(PropPlacement {
                    kind: AssetKind::Elem50CattailReeds,
                    x: rx,
                    y: terrain_y(rx, rz) - 0.06,
                    z: rz,
                    yaw: k as f32 * 0.7,
                    scale: [0.95, 0.90, 0.95],
                    tint: rtint,
                    floating: true,
                    solid_radius: 0.0,
                    spin_speed: 0.0,
                });
            }
        }
    }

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
