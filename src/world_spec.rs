//! Single Source of Truth for the 128m x 128m playable (+ 168m x 168m scenic)
//! Emerald Gorge MOBA battlefield:
//! - Southwest (Blue Side): Primal Ancient Forest Nature (`-X, +Z`)
//! - Northeast (Red Side): Matte Storybook Steam-Forge Industry (`+X, -Z`)
//! - Central diagonal jade river (`x == z`, width 11.0m)
//! - Three 10.5m lanes (Top, Mid, Bot), +1.8m high-ground bases with 3 ramps each
//! - 18 symmetrical towers (8.2m range), 2 nexuses, 6 healing wells, 4 merc camps, 2 river bosses
//! - 22 symmetrical MOBA tall-grass stealth bushes (`SoftFoliage`, height 1.35..1.65m)

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const PLAYABLE_HALF: f32 = 64.0;
pub const SCENIC_HALF: f32 = 84.0;
pub const LANE_WIDTH: f32 = 10.5;
pub const RIVER_HALF_WIDTH: f32 = 5.5;
pub const WATER_SURFACE_Y: f32 = -0.18;
pub const RIVER_BED_Y: f32 = -0.88;
pub const HIGH_GROUND_Y: f32 = 1.80;
pub const TOWER_RANGE: f32 = 8.2;
pub const TOWER_COLLISION_R: f32 = 1.65;
pub const NEXUS_COLLISION_R: f32 = 2.40;
pub const HERO_SELECT_PEDESTAL: (f32, f32) = (-20.5, 16.5);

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
    pub team_side: Option<Team>, // None = neutral river boss pit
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
    /// Oriented bounding box containment test for MOBA tall-grass stealth.
    pub fn contains(&self, x: f32, z: f32) -> bool {
        let dx = x - self.center.x;
        let dz = z - self.center.z;
        let (s, c) = self.yaw.sin_cos();
        let lx = dx * c + dz * s;
        let lz = -dx * s + dz * c;
        let nx = lx / self.half_w;
        let nz = lz / self.half_d;
        // Rounded stadium footprint matches natural bush silhouette without sharp box corners
        nx * nx + nz * nz <= 1.05
    }

    /// Smooth `0..1` stealth bush density weight for lifting grass blade height in `sward` / terrain.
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

    // 21 Milestone 1 Custom Tripo Slots (drop-in GLB or matte gouache architectural stand-in)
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

    /// Stem of `<stem>.glb` and `<stem>_rgba.png` under `assets/scene/props/`.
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

    /// Material class matching `element/src/bin/hero3d/gouache.rs`:
    /// `0` = stone/masonry/iron, `1` = wood/bark, `2` = foliage/normal-transfer canopy/reeds.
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

/// Smooth value noise in `[0, 1]` for organic hills and micro-relief.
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

/// Distance to a line segment `ab`.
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
    // Diagonal axis across the central river (`x - z == 0`).
    let diag = (x - z) * std::f32::consts::FRAC_1_SQRT_2;
    let warp = (vnoise(x * 0.06 + 4.1, z * 0.06 - 2.3) - 0.5) * 4.5;
    smoothstep(-8.0, 8.0, diag + warp)
}

/// Signed distance to the central diagonal river centerline (`x == z`), in meters.
pub fn river_center_dist(x: f32, z: f32) -> f32 {
    let along = (x + z) * std::f32::consts::FRAC_1_SQRT_2;
    let meander = (along * 0.065).sin() * 2.2;
    ((x - z) * std::f32::consts::FRAC_1_SQRT_2 - meander).abs()
}

/// River water depth (`> 0` inside river channel, `0` on dry land).
pub fn river_depth(x: f32, z: f32) -> f32 {
    // Keep the river cutting cleanly across the map from NW (-64,-64) to SE (+64,+64).
    let d = river_center_dist(x, z);
    // Gentle widening at the two River Boss pits (-22,-22) and (+22,+22).
    let nw_pit = (x + 22.0).hypot(z + 22.0);
    let se_pit = (x - 22.0).hypot(z - 22.0);
    let pit_expand = (1.0 - smoothstep(4.0, 10.5, nw_pit.min(se_pit))) * 2.6;
    let half_w = RIVER_HALF_WIDTH + pit_expand;
    if d >= half_w + 1.5 {
        return 0.0;
    }
    let bank = 1.0 - smoothstep(half_w - 2.2, half_w + 1.2, d);
    // Slight shallow ford at Mid-Lane crossing so minions/heroes splash across smoothly
    let mid_ford = 1.0 - smoothstep(2.0, 7.5, (x + z).abs() * std::f32::consts::FRAC_1_SQRT_2);
    let max_d = (WATER_SURFACE_Y - RIVER_BED_Y) * (1.0 - 0.42 * mid_ford);
    bank * max_d
}

/// High-ground factor in `[0, 1]` for both Blue SW (`-x + z`) and Red NE (`x - z`) bases.
/// Exact point symmetry: `high_ground_factor(x, z) == high_ground_factor(-x, -z)`.
pub fn high_ground_factor(x: f32, z: f32) -> f32 {
    // Blue corner (-64, +64): -x + z ranges up to 128. High-ground wall line sits around 70..77.
    let corner_metric = (-x + z).abs();
    // Only apply in the SW (-x > 0 && z > 0) and NE (x > 0 && -z > 0) quadrants.
    let in_base_quad = (x <= 8.0 && z >= -8.0) || (x >= -8.0 && z <= 8.0);
    if !in_base_quad || corner_metric < 58.0 {
        return 0.0;
    }
    // Check distance to the 3 symmetrical base ramp corridors (Mid, Top, Bot) so ramps rise smoothly.
    let ax = x.abs();
    let az = z.abs();
    let mid_ramp = (ax - az).abs() < 6.5;
    let side_ramp = (ax - 53.0).abs() < 6.5 || (az - 53.0).abs() < 6.5;
    if mid_ramp || side_ramp {
        smoothstep(62.0, 77.0, corner_metric)
    } else {
        smoothstep(68.2, 72.2, corner_metric)
    }
}

/// `0.0..1.0` factor indicating paved road/lane/base plaza (zero grass grows here).
pub fn lane_road_factor(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);
    let half = LANE_WIDTH * 0.5;
    let d_mid = seg_dist(p, Vec2::new(-52.0, 52.0), Vec2::new(52.0, -52.0));
    let d_top_w = seg_dist(p, Vec2::new(-53.0, 38.0), Vec2::new(-53.0, -53.0));
    let d_top_n = seg_dist(p, Vec2::new(-53.0, -53.0), Vec2::new(38.0, -53.0));
    let d_bot_s = seg_dist(p, Vec2::new(-38.0, 53.0), Vec2::new(53.0, 53.0));
    let d_bot_e = seg_dist(p, Vec2::new(53.0, 53.0), Vec2::new(53.0, -38.0));

    // Jungle connecting lanes (5.8m wide)
    let d_j1 = seg_dist(p, Vec2::new(-53.0, 4.0), Vec2::new(-28.0, 4.0));
    let d_j2 = seg_dist(p, Vec2::new(-28.0, 4.0), Vec2::new(-16.0, 16.0));
    let d_j3 = seg_dist(p, Vec2::new(-4.0, 28.0), Vec2::new(-4.0, 53.0));
    let d_j4 = seg_dist(p, Vec2::new(-4.0, 28.0), Vec2::new(-16.0, 16.0));
    let d_j5 = seg_dist(p, Vec2::new(53.0, -4.0), Vec2::new(28.0, -4.0));
    let d_j6 = seg_dist(p, Vec2::new(28.0, -4.0), Vec2::new(16.0, -16.0));
    let d_j7 = seg_dist(p, Vec2::new(4.0, -28.0), Vec2::new(4.0, -53.0));
    let d_j8 = seg_dist(p, Vec2::new(4.0, -28.0), Vec2::new(16.0, -16.0));

    let main_d = d_mid.min(d_top_w).min(d_top_n).min(d_bot_s).min(d_bot_e);
    let jungle_d = d_j1
        .min(d_j2)
        .min(d_j3)
        .min(d_j4)
        .min(d_j5)
        .min(d_j6)
        .min(d_j7)
        .min(d_j8);

    let main_w = 1.0 - smoothstep(half - 1.2, half + 1.4, main_d);
    let jungle_w = 1.0 - smoothstep(2.1, 3.6, jungle_d);

    // Base plazas on both high grounds
    let blue_plaza = 1.0 - smoothstep(14.0, 19.0, p.distance(Vec2::new(-49.0, 49.0)));
    let red_plaza = 1.0 - smoothstep(14.0, 19.0, p.distance(Vec2::new(49.0, -49.0)));

    // 4 Mercenary camp circular clearings
    let mut camp_w: f32 = 0.0;
    for c in MERC_CAMPS {
        camp_w = camp_w.max(1.0 - smoothstep(c.radius - 1.2, c.radius + 1.5, p.distance(c.pos)));
    }

    main_w
        .max(jungle_w * 0.85)
        .max(blue_plaza)
        .max(red_plaza)
        .max(camp_w * 0.90)
}

/// Exact world height `terrain_y(x, z)` in real meters (Y-up).
/// Strictly point-symmetric inside playable bounds (`terrain_y(x,z) ≈ terrain_y(-x,-z)`).
pub fn terrain_y(x: f32, z: f32) -> f32 {
    let hg = high_ground_factor(x, z) * HIGH_GROUND_Y;
    let r_depth = river_depth(x, z);
    let river_carve = if r_depth > 0.0 {
        // Carve river smoothly below WATER_SURFACE_Y
        -(r_depth + 0.18) * (1.0 - high_ground_factor(x, z))
    } else {
        0.0
    };

    // Scenic outer mountain & cliff frame beyond playable 64m edge so camera never sees void
    let edge = x.abs().max(z.abs());
    let rim = if edge > PLAYABLE_HALF - 1.5 {
        let t = smoothstep(PLAYABLE_HALF - 1.5, SCENIC_HALF - 2.0, edge);
        // Symmetric radial ridgeline modulation
        let ang = z.atan2(x);
        let peak = 0.65 + 0.35 * ((ang * 5.0).sin() * 0.5 + 0.5);
        // Keep river entry/exit gorge slightly lower at NW & SE
        let gorge = 1.0 - 0.65 * (1.0 - smoothstep(6.0, 16.0, river_center_dist(x, z)));
        t * (7.5 + 4.5 * peak) * gorge
    } else {
        0.0
    };

    // Subtle organic meadow undulation ONLY off-lane and off-river (symmetric!)
    let road = lane_road_factor(x, z);
    let micro = if road < 0.8 && r_depth == 0.0 && edge < PLAYABLE_HALF {
        let sx = x.abs();
        let sz = z.abs();
        let wave = ((sx * 0.11).sin() * (sz * 0.11).cos()) * 0.14;
        wave * (1.0 - road) * (1.0 - high_ground_factor(x, z))
    } else {
        0.0
    };

    hg + river_carve + rim + micro
}

/// Surface normal of `terrain_y(x, z)` by central differences.
pub fn terrain_normal(x: f32, z: f32) -> [f32; 3] {
    let eps = 0.35;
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

/// 18 Symmetrical Towers (9 Blue + 9 Red), 2 Nexuses, 2 Fountains, 6 Healing Wells.
pub fn structures() -> Vec<StructureSpec> {
    let mut out = Vec::with_capacity(28);

    // Blue 9 Towers (Tier 1 outer, Tier 2 inner, Tier 3 highground)
    let blue_towers: [(Lane, u8, Vec2); 9] = [
        // Top (West edge)
        (Lane::Top, 1, Vec2::new(-53.0, -18.0)),
        (Lane::Top, 2, Vec2::new(-53.0, 10.0)),
        (Lane::Top, 3, Vec2::new(-53.0, 31.0)),
        // Mid (Diagonal SW)
        (Lane::Mid, 1, Vec2::new(-16.0, 16.0)),
        (Lane::Mid, 2, Vec2::new(-28.0, 28.0)),
        (Lane::Mid, 3, Vec2::new(-38.5, 38.5)),
        // Bot (South edge)
        (Lane::Bot, 1, Vec2::new(18.0, 53.0)),
        (Lane::Bot, 2, Vec2::new(-10.0, 53.0)),
        (Lane::Bot, 3, Vec2::new(-31.0, 53.0)),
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
        pos: Vec2::new(-47.0, 47.0),
        radius: NEXUS_COLLISION_R,
        range: 9.0,
        yaw: -FRAC_PI_4,
    });
    out.push(StructureSpec {
        id: "RED_NEXUS",
        team: Team::Red,
        kind: StructureKind::Nexus,
        pos: Vec2::new(47.0, -47.0),
        radius: NEXUS_COLLISION_R,
        range: 9.0,
        yaw: 3.0 * FRAC_PI_4,
    });

    // 2 Fountains
    out.push(StructureSpec {
        id: "BLUE_FOUNTAIN",
        team: Team::Blue,
        kind: StructureKind::Fountain,
        pos: Vec2::new(-57.0, 57.0),
        radius: 3.2,
        range: 0.0,
        yaw: -FRAC_PI_4,
    });
    out.push(StructureSpec {
        id: "RED_FOUNTAIN",
        team: Team::Red,
        kind: StructureKind::Fountain,
        pos: Vec2::new(57.0, -57.0),
        radius: 3.2,
        range: 0.0,
        yaw: 3.0 * FRAC_PI_4,
    });

    // 6 Healing Wells (HotS-inspired, behind Tier-1 towers: 3 Blue dew basins + 3 Red steam valves)
    let blue_wells = [
        ("BW_TOP", Vec2::new(-48.5, -13.5)),
        ("BW_MID", Vec2::new(-21.0, 21.0)),
        ("BW_BOT", Vec2::new(13.5, 48.5)),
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
        pos: Vec2::new(-29.0, 4.0),
        radius: 5.0,
    },
    CampSpec {
        id: "BLUE_TREANT_CAMP",
        team_side: Some(Team::Blue),
        name: "盘根古树灵营地",
        pos: Vec2::new(-4.0, 29.0),
        radius: 5.0,
    },
    CampSpec {
        id: "RED_HOUND_CAMP",
        team_side: Some(Team::Red),
        name: "发条齿轮猎犬营地",
        pos: Vec2::new(29.0, -4.0),
        radius: 5.0,
    },
    CampSpec {
        id: "RED_GOLEM_CAMP",
        team_side: Some(Team::Red),
        name: "锅炉重甲巨像营地",
        pos: Vec2::new(4.0, -29.0),
        radius: 5.0,
    },
    CampSpec {
        id: "NW_TORTOISE_BOSS",
        team_side: None,
        name: "西北河道古龟巨灵坑",
        pos: Vec2::new(-22.0, -22.0),
        radius: 6.2,
    },
    CampSpec {
        id: "SE_MECHTURTLE_BOSS",
        team_side: None,
        name: "东南河道机甲龟坑",
        pos: Vec2::new(22.0, 22.0),
        radius: 6.2,
    },
];

/// 22 Exact Point-Symmetric MOBA Tall-Grass Stealth Bushes (`SoftFoliage`, height 1.35..1.65m).
pub fn bush_zones() -> [BushZone; 22] {
    // 11 Blue/NW half bushes on dry land, each paired with its exact central mirror `(-x, -z)`.
    let half: [(Vec2, f32, f32, f32, BushBiome); 11] = [
        // 1. Mid-lane flanking twin bush (dry bank adjacent to Mid & river crossing)
        (Vec2::new(-16.0, -1.5), 4.2, 2.0, -FRAC_PI_4, BushBiome::RiverReed),
        // 2-4. Top lane West stretch (3 bushes: outer lane pair + tri-bush)
        (Vec2::new(-59.5, 4.0), 1.9, 4.6, 0.0, BushBiome::BlueForest),
        (Vec2::new(-59.5, -24.0), 1.9, 4.6, 0.0, BushBiome::BlueForest),
        (Vec2::new(-44.0, -22.0), 3.4, 2.0, 0.25, BushBiome::BlueForest),
        // 5-7. Top lane North stretch (3 bushes: outer lane pair + tri-bush)
        (Vec2::new(-24.0, -59.5), 4.6, 1.9, 0.0, BushBiome::RedDryReed),
        (Vec2::new(4.0, -59.5), 4.6, 1.9, 0.0, BushBiome::RedDryReed),
        (Vec2::new(-22.0, -44.0), 2.0, 3.4, -0.25, BushBiome::RedDryReed),
        // 8-9. River bank & jungle entrance ambush bushes (dry side overlooking Boss pit)
        (Vec2::new(-27.0, -8.0), 3.4, 1.9, FRAC_PI_4, BushBiome::RiverReed),
        (Vec2::new(-34.5, -9.5), 3.2, 1.9, 0.3, BushBiome::BlueForest),
        // 10-11. Blue jungle mercenary camp ambush bushes
        (Vec2::new(-21.0, 8.0), 3.1, 1.8, -0.35, BushBiome::BlueForest),
        (Vec2::new(-10.0, 35.0), 3.2, 1.8, 0.25, BushBiome::BlueForest),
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

/// Returns the bush index if `(x, z)` lies inside one of the 22 MOBA stealth bushes.
pub fn bush_at(x: f32, z: f32) -> Option<u8> {
    for b in bush_zones() {
        if b.contains(x, z) {
            return Some(b.id);
        }
    }
    None
}

/// Maximum stealth bush density `[0, 1]` at `(x, z)` for lifting grass blades up to 1.65m.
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

/// Grass blade height in meters at `(x, z)` — directly mirrors `element/src/bin/hero3d/sward.rs`
/// `spot.length`, extended so the 22 MOBA stealth bushes grow tall (`1.35..1.65m`)!
pub fn grass_height_at(x: f32, z: f32) -> f32 {
    if x.abs() > PLAYABLE_HALF + 8.0 || z.abs() > PLAYABLE_HALF + 8.0 {
        return 0.0;
    }
    if river_depth(x, z) > 0.02 {
        return 0.0;
    }
    let (bw, _) = bush_weight_at(x, z);
    if bw > 0.05 {
        let var = 0.90 + 0.20 * vnoise(x * 0.7, z * 0.7);
        return (1.42 * bw * var).clamp(0.45, 1.65);
    }
    let road = lane_road_factor(x, z);
    if road > 0.55 {
        return 0.0;
    }
    let n = terrain_normal(x, z);
    if n[1] < 0.84 {
        return 0.0;
    }
    let patch = 0.72 + 0.56 * vnoise(x * 0.14 + 3.0, z * 0.14 - 2.0);
    (0.32 * patch * (1.0 - road * 1.4)).clamp(0.0, 0.44)
}

/// Deterministic scene prop manifest placing all 31 reused `element` Tripo GLBs
/// + all 21 Milestone 1 custom building/Red-Industry slots.
pub fn build_scene_props() -> Vec<PropPlacement> {
    let mut props = Vec::with_capacity(420);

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

    // 1. Structures: 18 Towers + 2 Nexuses + 2 Fountains + 6 Healing Wells
    for s in structures() {
        let kind = match (s.team, s.kind) {
            (Team::Blue, StructureKind::Tower(_, _)) => AssetKind::Bb01BlueTower,
            (Team::Red, StructureKind::Tower(_, _)) => AssetKind::Rb01RedTower,
            (Team::Blue, StructureKind::Nexus) => AssetKind::Bb02BlueNexus,
            (Team::Red, StructureKind::Nexus) => AssetKind::Rb02RedNexus,
            (Team::Blue, StructureKind::Fountain) => AssetKind::Bb03BlueFountain,
            (Team::Red, StructureKind::Fountain) => AssetKind::Rb03RedForgeFountain,
            // Blue Healing Well directly reuses element 08_dew_stone_basin.glb!
            (Team::Blue, StructureKind::HealingWell) => AssetKind::Elem08DewBasin,
            (Team::Red, StructureKind::HealingWell) => AssetKind::Pr01RedSteamValve,
        };
        let sc = if matches!(s.kind, StructureKind::HealingWell) {
            [1.15, 1.15, 1.15]
        } else {
            [1.0, 1.0, 1.0]
        };
        put(&mut props, kind, s.pos.x, s.pos.z, s.yaw, sc, s.radius);
    }

    // 2. High-Ground Ramps (3 Blue reused 40_dry_stone_stair_flight + BB04 gates straddling ramp top; 3 Red RE02 + RB04)
    let blue_ramps = [
        (Vec2::new(-53.0, 17.5), Vec2::new(-53.0, 20.5), 0.0),
        (Vec2::new(-34.5, 34.5), Vec2::new(-36.5, 36.5), -FRAC_PI_4),
        (Vec2::new(-17.5, 53.0), Vec2::new(-20.5, 53.0), -FRAC_PI_2),
    ];
    for (p, gp, yaw) in blue_ramps {
        put(
            &mut props,
            AssetKind::Elem40DryStoneStair,
            p.x,
            p.z,
            yaw,
            [1.25, 1.05, 1.35],
            0.0,
        );
        put(
            &mut props,
            AssetKind::Bb04BlueHighgroundGate,
            gp.x,
            gp.z,
            yaw,
            [1.15, 1.0, 1.0],
            0.0,
        );
        let rp = p.mirror();
        let rgp = gp.mirror();
        put(
            &mut props,
            AssetKind::Re02RedIronStair,
            rp.x,
            rp.z,
            yaw + PI,
            [1.25, 1.05, 1.35],
            0.0,
        );
        put(
            &mut props,
            AssetKind::Rb04RedHighgroundGate,
            rgp.x,
            rgp.z,
            yaw + PI,
            [1.15, 1.0, 1.0],
            0.0,
        );
    }

    // 3. High-Ground Perimeter Walls (Blue reused 54_ruin_curved_wall_segment vs Red RE01)
    let blue_walls = [
        (Vec2::new(-45.0, 26.0), -0.78),
        (Vec2::new(-41.0, 30.0), -0.78),
        (Vec2::new(-30.0, 41.0), -0.78),
        (Vec2::new(-26.0, 45.0), -0.78),
    ];
    for (p, yaw) in blue_walls {
        put(&mut props, AssetKind::Elem54CurvedWall, p.x, p.z, yaw, [1.2, 1.45, 1.15], 1.4);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re01RedBrickWall, rp.x, rp.z, yaw + PI, [1.2, 1.45, 1.15], 1.4);
    }

    // 4. River Bridges (Blue NW crossing reused 44_saddle_timber_bridge; Red SE crossing RE03 iron truss)
    put(&mut props, AssetKind::Elem44TimberBridge, -36.0, -36.0, -FRAC_PI_4, [1.15, 1.0, 1.18], 0.0);
    put(&mut props, AssetKind::Re03RedTrussBridge, 36.0, 36.0, -FRAC_PI_4, [1.15, 1.0, 1.18], 0.0);

    // 5. Riverbank Spinning Waterwheel Landmark (reused element 27_wooden_waterwheel_mill + forks!)
    let (wx, wz) = (-11.5, -17.5);
    let wy = WATER_SURFACE_Y + 0.55;
    props.push(PropPlacement {
        kind: AssetKind::Elem27Waterwheel,
        x: wx,
        y: wy,
        z: wz,
        yaw: -FRAC_PI_4,
        scale: [1.45, 1.45, 1.45],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 1.1,
        spin_speed: 0.72,
    });
    props.push(PropPlacement {
        kind: AssetKind::Elem27WaterwheelForks,
        x: wx,
        y: WATER_SURFACE_Y - 0.15,
        z: wz,
        yaw: -FRAC_PI_4,
        scale: [1.45, 1.45, 1.45],
        tint: [1.0, 1.0, 1.0],
        floating: true,
        solid_radius: 0.0,
        spin_speed: 0.0,
    });

    // 6. Hero Select 3D Stage Mossy Stone Pedestal (reused 56_pentatonic_chime_pad) + Merc Camp Pads
    put(
        &mut props,
        AssetKind::Elem56ChimePad,
        HERO_SELECT_PEDESTAL.0,
        HERO_SELECT_PEDESTAL.1,
        0.0,
        [1.35, 1.35, 1.35],
        0.0,
    );
    for camp in MERC_CAMPS {
        if camp.team_side == Some(Team::Blue) {
            put(&mut props, AssetKind::Elem56ChimePad, camp.pos.x, camp.pos.z, 0.4, [1.4, 1.0, 1.4], 0.0);
        }
    }

    // 7. Jungle Dividing Cliff Walls & Landmarks (Blue reused 42_layered_cliff_buttress vs Red RE05)
    let blue_cliffs = [
        (Vec2::new(-38.0, -4.0), 0.3, 1.35),
        (Vec2::new(-34.0, -8.0), 1.1, 1.25),
        (Vec2::new(-22.5, 1.5), -0.4, 1.25),
        (Vec2::new(-38.0, 18.0), 0.7, 1.40),
        (Vec2::new(-16.0, 34.0), -0.6, 1.30),
        (Vec2::new(4.0, 38.0), 0.2, 1.35),
        (Vec2::new(8.0, 34.0), 1.4, 1.20),
        (Vec2::new(-2.0, 18.0), 0.9, 1.25),
    ];
    for (p, yaw, sc) in blue_cliffs {
        put(&mut props, AssetKind::Elem42CliffButtress, p.x, p.z, yaw, [sc, sc * 1.15, sc], 2.1 * sc);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re05RedSlagCliff, rp.x, rp.z, yaw + PI, [sc, sc * 1.15, sc], 2.1 * sc);
    }

    // 8. Jungle Entrance Arches (Blue reused 01_dolmen_stone_arch vs Red RE06 iron pipe arch)
    let blue_arches = [
        (Vec2::new(-42.0, 4.0), FRAC_PI_2),
        (Vec2::new(-4.0, 42.0), 0.0),
    ];
    for (p, yaw) in blue_arches {
        put(&mut props, AssetKind::Elem01DolmenArch, p.x, p.z, yaw, [1.45, 1.45, 1.35], 0.0);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re06RedPipeArch, rp.x, rp.z, yaw + PI, [1.45, 1.45, 1.35], 0.0);
    }

    // 9. Blue Ancient Forest Canopy Trees & Pines vs Red Charred Ironwood Trees & Chimneys
    let blue_trees = [
        (Vec2::new(-44.0, 16.0), AssetKind::Elem25CanopyTree, 1.25),
        (Vec2::new(-32.0, 16.0), AssetKind::Elem25CanopyTree, 1.15),
        (Vec2::new(-22.0, 38.0), AssetKind::Elem25CanopyTree, 1.30),
        (Vec2::new(-12.0, 12.0), AssetKind::Elem06CliffTree, 1.10),
        (Vec2::new(-44.0, -10.0), AssetKind::Elem25CanopyTree, 1.20),
        (Vec2::new(-38.0, -28.0), AssetKind::Elem41AlpinePine, 1.15),
        (Vec2::new(-28.0, -36.0), AssetKind::Elem41AlpinePine, 1.25),
        (Vec2::new(-62.0, 38.0), AssetKind::Elem25CanopyTree, 1.45),
        (Vec2::new(-38.0, 62.0), AssetKind::Elem25CanopyTree, 1.45),
        (Vec2::new(-64.0, -4.0), AssetKind::Elem41AlpinePine, 1.40),
        (Vec2::new(4.0, 64.0), AssetKind::Elem41AlpinePine, 1.40),
        (Vec2::new(-46.0, 64.0), AssetKind::Elem06CliffTree, 1.35),
        (Vec2::new(-64.0, 46.0), AssetKind::Elem06CliffTree, 1.35),
    ];
    for (idx, (p, kind, sc)) in blue_trees.into_iter().enumerate() {
        let yaw = idx as f32 * 1.37;
        put(&mut props, kind, p.x, p.z, yaw, [sc, sc, sc], 1.2);
        let rp = p.mirror();
        let red_kind = if idx % 3 == 0 {
            AssetKind::Re04RedChimney
        } else {
            AssetKind::Re10RedCharredTree
        };
        put(&mut props, red_kind, rp.x, rp.z, yaw + PI, [sc, sc, sc], 1.2);
    }

    // 10. All remaining direct-reuse element natural props on Blue half & Riverbanks
    // Lanterns (02 cairn, 03 shrine) vs Red Furnace Lamps (RE09)
    let lantern_pts = [
        (Vec2::new(-22.0, 14.0), AssetKind::Elem02LanternCairn),
        (Vec2::new(-14.0, 22.0), AssetKind::Elem03LanternShrine),
        (Vec2::new(-46.0, 38.0), AssetKind::Elem02LanternCairn),
        (Vec2::new(-38.0, 46.0), AssetKind::Elem03LanternShrine),
        (Vec2::new(-47.0, -10.0), AssetKind::Elem02LanternCairn),
        (Vec2::new(10.0, 47.0), AssetKind::Elem03LanternShrine),
    ];
    for (idx, (p, kind)) in lantern_pts.into_iter().enumerate() {
        put(&mut props, kind, p.x, p.z, idx as f32 * 0.9, [1.25, 1.25, 1.25], 0.45);
        let rp = p.mirror();
        put(&mut props, AssetKind::Re09RedLampPost, rp.x, rp.z, idx as f32 * 0.9 + PI, [1.25, 1.25, 1.25], 0.45);
    }

    // Standing monoliths (09) around Blue Nexus & camp markers; Mossy boulders (07) vs Red slag boulders (RE07)
    let monolith_pts = [
        Vec2::new(-52.5, 42.5),
        Vec2::new(-42.5, 52.5),
        Vec2::new(-25.5, 8.5),
        Vec2::new(-8.5, 25.5),
    ];
    for (i, p) in monolith_pts.into_iter().enumerate() {
        put(&mut props, AssetKind::Elem09StandingMonolith, p.x, p.z, i as f32 * 0.8, [1.35, 1.55, 1.35], 0.7);
    }

    let boulder_pts = [
        Vec2::new(-26.0, -4.0),
        Vec2::new(-15.0, 26.0),
        Vec2::new(-46.0, 10.0),
        Vec2::new(-10.0, 46.0),
        Vec2::new(-32.0, -18.0),
        Vec2::new(-8.0, 14.0),
    ];
    for (i, p) in boulder_pts.into_iter().enumerate() {
        let sc = 1.05 + (i % 3) as f32 * 0.22;
        put(&mut props, AssetKind::Elem07MossyBoulder, p.x, p.z, i as f32 * 1.2, [sc, sc, sc], 0.9 * sc);
        let rp = p.mirror();
        let rkind = if i % 2 == 0 {
            AssetKind::Re07RedSlagBoulder
        } else {
            AssetKind::Re08RedGearScrap
        };
        put(&mut props, rkind, rp.x, rp.z, i as f32 * 1.2 + PI, [sc, sc, sc], 0.9 * sc);
    }

    // Blue Fountain cliff backdrop (24 wet fissure, 23 earth cliff, 21 moss vines)
    put(&mut props, AssetKind::Elem24WetFissure, -61.5, 61.5, -FRAC_PI_4, [2.1, 2.2, 1.9], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -65.0, 24.0, FRAC_PI_2, [2.2, 2.0, 1.8], 0.0);
    put(&mut props, AssetKind::Elem23EarthCliff, -24.0, 65.0, 0.0, [2.2, 2.0, 1.8], 0.0);
    put(&mut props, AssetKind::Elem21MossVines, -54.0, 54.0, -FRAC_PI_4, [1.5, 1.5, 1.5], 0.0);
    put(&mut props, AssetKind::Elem21MossVines, -19.0, 19.0, 0.5, [1.3, 1.3, 1.3], 0.0);

    // Mid-lane ancient stone paving & cracked slabs (10, 13) + Red steam vent grates (RE12)
    for step in [-22.0f32, -11.0, -4.0] {
        put(&mut props, AssetKind::Elem10FlagstoneSlab, step, -step, -FRAC_PI_4, [1.6, 0.6, 1.6], 0.0);
        put(&mut props, AssetKind::Elem13CrackedSlab, step - 3.5, -step + 3.5, 0.3, [1.4, 0.5, 1.4], 0.0);
        put(&mut props, AssetKind::Re12RedSteamVent, -step, step, -FRAC_PI_4, [1.2, 1.0, 1.2], 0.0);
    }

    // Blue forest accents: mossy log (43), trail stump (63), dense hedge borders (55), wildflowers (17), grass tufts (16)
    put(&mut props, AssetKind::Elem43MossyLog, -41.0, 20.0, 0.6, [0.55, 0.65, 0.55], 0.8);
    put(&mut props, AssetKind::Elem63TrailStump, -24.0, 14.0, 0.4, [1.0, 1.0, 1.0], 0.5);
    put(&mut props, AssetKind::Elem63TrailStump, -14.0, 42.0, 1.7, [1.0, 1.0, 1.0], 0.5);
    for (p, yaw) in [
        (Vec2::new(-45.5, 2.0), FRAC_PI_2),
        (Vec2::new(-2.0, 45.5), 0.0),
        (Vec2::new(-32.0, 24.0), -FRAC_PI_4),
    ] {
        put(&mut props, AssetKind::Elem55HedgeShrub, p.x, p.z, yaw, [1.1, 1.05, 1.1], 0.0);
    }
    for (i, p) in [
        Vec2::new(-18.0, 23.0),
        Vec2::new(-23.0, 18.0),
        Vec2::new(-36.0, 12.0),
        Vec2::new(-12.0, 36.0),
    ]
    .into_iter()
    .enumerate()
    {
        put(&mut props, AssetKind::Elem17Wildflower, p.x, p.z, i as f32, [1.5, 1.5, 1.5], 0.0);
        put(&mut props, AssetKind::Elem16GrassTuft, p.x + 1.4, p.z - 1.2, i as f32 + 0.5, [1.5, 1.5, 1.5], 0.0);
    }

    // Riverbank pebbles (11) & floating lily pads (19) along the diagonal jade river
    for k in -4..=4 {
        let t = k as f32 * 11.5;
        let rx = t;
        let rz = t;
        if t.abs() > 4.0 {
            props.push(PropPlacement {
                kind: AssetKind::Elem19LilyPad,
                x: rx + 2.2,
                y: WATER_SURFACE_Y + 0.02,
                z: rz - 2.0,
                yaw: k as f32 * 1.1,
                scale: [1.5, 1.0, 1.5],
                tint: [1.0, 1.0, 1.0],
                floating: true,
                solid_radius: 0.0,
                spin_speed: 0.0,
            });
            put(&mut props, AssetKind::Elem11RiverPebbles, rx - 5.2, rz + 4.8, k as f32, [1.6, 1.4, 1.6], 0.0);
        }
    }

    // 11. Anchor all 22 MOBA Tall-Grass Stealth Bushes with lush reused reeds/silvergrass/ferns (Blue/River)
    //     or dry scorched reeds (Red half) — SoftFoliage zero collision!
    for b in bush_zones() {
        let (primary, secondary) = match b.biome {
            BushBiome::RiverReed => (AssetKind::Elem50CattailReeds, AssetKind::Elem53Silvergrass),
            BushBiome::BlueForest => (AssetKind::Elem53Silvergrass, AssetKind::Elem18FernBush),
            BushBiome::RedDryReed => (AssetKind::Re11RedDryReeds, AssetKind::Elem53Silvergrass),
        };
        let (s, c) = b.yaw.sin_cos();
        let spread = (b.half_w.max(b.half_d) * 0.52).min(2.2);
        for offset in [-spread, 0.0, spread] {
            let (ox, oz) = if b.half_w >= b.half_d {
                (offset * c, offset * s)
            } else {
                (-offset * s, offset * c)
            };
            let px = b.center.x + ox;
            let pz = b.center.z + oz;
            let k = if offset == 0.0 { primary } else { secondary };
            let sc = if k == AssetKind::Elem18FernBush { 1.45 } else { 0.82 };
            let mut pl = PropPlacement {
                kind: k,
                x: px,
                y: terrain_y(px, pz),
                z: pz,
                yaw: b.yaw + offset * 0.6,
                scale: [sc, sc * 0.82, sc],
                tint: if b.biome == BushBiome::RedDryReed && k == AssetKind::Elem53Silvergrass {
                    [0.92, 0.72, 0.52]
                } else if b.biome == BushBiome::BlueForest && k == AssetKind::Elem53Silvergrass {
                    [0.62, 0.92, 0.56]
                } else {
                    [1.0, 1.0, 1.0]
                },
                floating: false,
                solid_radius: 0.0,
                spin_speed: 0.0,
            };
            if river_depth(px, pz) > 0.05 {
                pl.y = WATER_SURFACE_Y - 0.15;
                pl.floating = true;
            }
            props.push(pl);
        }
    }

    props
}

/// Extract solid cylindrical colliders for movement resolution (zero colliders on `SoftFoliage`!).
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
