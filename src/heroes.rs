//! Complete 50-Hero Mature Dark-Mythic Roster Specification (10 per role,
//! 10 mirror-free Launch Starters, strictly 1 Passive + 3..=4 Actives).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Tank,
    Mage,
    Jungle,
    Marksman,
    Support,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Self::Tank,
        Self::Mage,
        Self::Jungle,
        Self::Marksman,
        Self::Support,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Tank => "TANK",
            Self::Mage => "MAGE",
            Self::Jungle => "JUNGLE",
            Self::Marksman => "ADC",
            Self::Support => "SUPPORT",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lineage {
    PrimalBeast,
    DarkBog,
    SteamForge,
    AncientRuin,
    ScarredHuman,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VfxArchetype {
    FrostLance,
    StormLance,
    CinderFall,
    NovaBeam,
    VoltaicSnare,
    GlacialCrown,
}

#[derive(Clone, Copy, Debug)]
pub struct HeroSpec {
    pub id: &'static str,
    pub name_en: &'static str,
    pub role: Role,
    pub lineage: Lineage,
    pub starter_10: bool,
    pub passive_count: u8,
    pub active_count: u8,
    pub height_m: f32,
    pub radius_m: f32,
    pub speed_mps: f32,
    pub full_stride_m: f32,
    pub aa_range_m: f32,
    pub vfx: VfxArchetype,
    pub primary_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
}

macro_rules! hero {
    ($id:expr, $en:expr, $role:ident, $lin:ident, $st:expr, $ac:expr, $h:expr, $r:expr, $spd:expr, $str:expr, $aa:expr, $vfx:ident, $p:expr, $a:expr) => {
        HeroSpec {
            id: $id,
            name_en: $en,
            role: Role::$role,
            lineage: Lineage::$lin,
            starter_10: $st,
            passive_count: 1,
            active_count: $ac,
            height_m: $h,
            radius_m: $r,
            speed_mps: $spd,
            full_stride_m: $str,
            aa_range_m: $aa,
            vfx: VfxArchetype::$vfx,
            primary_rgb: $p,
            accent_rgb: $a,
        }
    };
}

pub const HEROES_50: [HeroSpec; 50] = [
    // ==================== TANK (10) ====================
    hero!("T01", "Xuanyue", Tank, PrimalBeast, true, 4, 2.25, 0.80, 3.78, 2.04, 2.2, CinderFall, [54, 72, 68], [238, 108, 42]),
    hero!("T02", "Furnacecore", Tank, SteamForge, true, 4, 2.34, 0.80, 3.72, 2.04, 2.3, CinderFall, [172, 56, 38], [244, 166, 54]),
    hero!("T03", "Witherbark", Tank, PrimalBeast, false, 4, 2.36, 0.78, 3.70, 2.02, 2.3, FrostLance, [64, 96, 62], [72, 218, 214]),
    hero!("T04", "Jawrend", Tank, PrimalBeast, false, 4, 2.18, 0.74, 3.82, 2.00, 2.2, CinderFall, [138, 86, 48], [216, 48, 46]),
    hero!("T05", "Monolith", Tank, AncientRuin, false, 3, 2.40, 0.80, 3.64, 2.06, 2.3, GlacialCrown, [118, 134, 138], [62, 198, 224]),
    hero!("T06", "Ashenmail", Tank, AncientRuin, false, 4, 2.22, 0.76, 3.74, 2.00, 2.3, GlacialCrown, [58, 52, 68], [242, 114, 48]),
    hero!("T07", "Ironhoof", Tank, SteamForge, false, 4, 2.24, 0.78, 3.76, 2.02, 2.2, CinderFall, [146, 78, 52], [238, 184, 72]),
    hero!("T08", "Stormbear", Tank, PrimalBeast, false, 4, 2.28, 0.78, 3.80, 2.04, 2.2, VoltaicSnare, [218, 226, 232], [72, 164, 238]),
    hero!("T09", "Abysstoad", Tank, DarkBog, false, 4, 2.10, 0.78, 3.68, 1.98, 2.3, VoltaicSnare, [48, 92, 94], [198, 162, 76]),
    hero!("T10", "Brokenspear", Tank, ScarredHuman, false, 4, 1.98, 0.68, 3.78, 1.96, 2.2, FrostLance, [46, 76, 132], [228, 176, 68]),

    // ==================== MAGE (10) ====================
    hero!("M01", "Frostbone", Mage, PrimalBeast, true, 4, 2.04, 0.64, 3.68, 1.90, 6.2, GlacialCrown, [216, 232, 240], [56, 192, 232]),
    hero!("M02", "Eclipse", Mage, AncientRuin, false, 4, 2.12, 0.62, 3.66, 1.88, 6.5, NovaBeam, [42, 48, 86], [248, 194, 74]),
    hero!("M03", "Plaguebeak", Mage, SteamForge, false, 4, 1.98, 0.62, 3.74, 1.88, 5.8, VoltaicSnare, [118, 48, 42], [116, 206, 72]),
    hero!("M04", "Abyssmother", Mage, DarkBog, false, 4, 2.16, 0.64, 3.64, 1.86, 6.4, NovaBeam, [82, 46, 118], [96, 224, 226]),
    hero!("M05", "Vixenflame", Mage, PrimalBeast, false, 4, 1.88, 0.60, 3.82, 1.92, 6.0, StormLance, [186, 46, 52], [72, 208, 246]),
    hero!("M06", "Inkmancer", Mage, AncientRuin, true, 4, 1.96, 0.62, 3.76, 1.90, 5.8, GlacialCrown, [34, 42, 48], [58, 212, 204]),
    hero!("M07", "Voltsnake", Mage, PrimalBeast, false, 4, 2.06, 0.64, 3.78, 1.90, 5.8, StormLance, [44, 132, 92], [242, 206, 66]),
    hero!("M08", "Porcelain", Mage, SteamForge, false, 4, 1.86, 0.60, 3.68, 1.84, 6.0, VoltaicSnare, [218, 204, 184], [198, 128, 48]),
    hero!("M09", "Ashwarlock", Mage, ScarredHuman, false, 4, 1.94, 0.62, 3.70, 1.88, 6.0, CinderFall, [68, 42, 38], [244, 102, 34]),
    hero!("M10", "Inkcrane", Mage, PrimalBeast, false, 4, 2.00, 0.60, 3.80, 1.92, 5.6, StormLance, [232, 226, 214], [192, 42, 48]),

    // ==================== JUNGLE (10) ====================
    hero!("J01", "Ravenscar", Jungle, PrimalBeast, true, 4, 1.98, 0.62, 4.02, 2.00, 2.0, VoltaicSnare, [68, 48, 96], [66, 224, 232]),
    hero!("J02", "Scythemaw", Jungle, DarkBog, true, 4, 2.04, 0.64, 4.00, 2.02, 2.2, StormLance, [54, 122, 62], [218, 72, 48]),
    hero!("J03", "Palewolf", Jungle, PrimalBeast, false, 4, 2.02, 0.64, 3.98, 2.00, 2.2, StormLance, [214, 218, 224], [176, 42, 48]),
    hero!("J04", "Gearhound", Jungle, SteamForge, false, 4, 1.82, 0.64, 4.04, 2.02, 2.1, StormLance, [166, 98, 46], [76, 206, 238]),
    hero!("J05", "Bloodthorn", Jungle, DarkBog, false, 4, 1.94, 0.62, 3.94, 1.96, 2.1, CinderFall, [188, 76, 42], [248, 184, 58]),
    hero!("J06", "Duskpard", Jungle, PrimalBeast, false, 4, 1.96, 0.62, 4.02, 2.02, 2.0, StormLance, [42, 46, 56], [234, 166, 56]),
    hero!("J07", "Hornetqueen", Jungle, DarkBog, false, 4, 1.96, 0.60, 4.00, 1.98, 2.2, StormLance, [218, 168, 42], [38, 38, 44]),
    hero!("J08", "Sporefiend", Jungle, DarkBog, false, 3, 1.88, 0.60, 3.94, 1.92, 4.8, VoltaicSnare, [118, 56, 146], [156, 228, 78]),
    hero!("J09", "Deepvolteel", Jungle, DarkBog, false, 4, 2.06, 0.64, 3.96, 1.98, 2.2, StormLance, [34, 92, 128], [134, 118, 248]),
    hero!("J10", "Nightblade", Jungle, ScarredHuman, false, 4, 1.90, 0.60, 4.04, 2.00, 2.0, VoltaicSnare, [48, 44, 52], [208, 46, 56]),

    // ==================== MARKSMAN (10) ====================
    hero!("A01", "Briarspine", Marksman, DarkBog, false, 3, 1.86, 0.60, 3.74, 1.90, 6.5, FrostLance, [92, 124, 56], [218, 124, 52]),
    hero!("A02", "Ironpivot", Marksman, SteamForge, true, 4, 1.98, 0.62, 3.74, 1.94, 6.5, NovaBeam, [168, 64, 44], [242, 186, 72]),
    hero!("A03", "Azurehawk", Marksman, PrimalBeast, false, 4, 1.92, 0.60, 3.82, 1.96, 6.4, StormLance, [48, 102, 164], [244, 198, 86]),
    hero!("A04", "Siegeclaw", Marksman, SteamForge, false, 4, 1.94, 0.72, 3.60, 1.86, 6.2, CinderFall, [176, 62, 42], [246, 148, 52]),
    hero!("A05", "Venomdart", Marksman, DarkBog, false, 4, 1.78, 0.58, 3.84, 1.88, 6.3, StormLance, [42, 134, 172], [184, 224, 66]),
    hero!("A06", "Cinderarm", Marksman, ScarredHuman, false, 4, 1.92, 0.60, 3.78, 1.92, 6.5, NovaBeam, [132, 62, 48], [76, 218, 232]),
    hero!("A07", "Bonespider", Marksman, SteamForge, false, 4, 1.84, 0.66, 3.74, 1.90, 6.8, NovaBeam, [196, 178, 152], [216, 64, 48]),
    hero!("A08", "Frostwolf", Marksman, ScarredHuman, true, 4, 1.90, 0.60, 3.78, 1.94, 6.5, FrostLance, [52, 92, 142], [164, 228, 248]),
    hero!("A09", "Shatterstone", Marksman, AncientRuin, false, 4, 1.94, 0.62, 3.80, 1.94, 6.0, NovaBeam, [122, 108, 96], [238, 158, 54]),
    hero!("A10", "Sunwasp", Marksman, DarkBog, false, 3, 1.88, 0.60, 3.82, 1.92, 6.6, NovaBeam, [224, 156, 38], [52, 46, 42]),

    // ==================== SUPPORT (10) ====================
    hero!("S01", "Soullantern", Support, AncientRuin, true, 4, 2.08, 0.64, 3.88, 1.96, 4.6, GlacialCrown, [42, 86, 82], [86, 238, 212]),
    hero!("S02", "Elderwyrm", Support, PrimalBeast, false, 4, 2.02, 0.64, 3.90, 1.94, 5.8, VoltaicSnare, [48, 146, 108], [238, 216, 118]),
    hero!("S03", "Cocoonweaver", Support, DarkBog, false, 3, 1.94, 0.62, 3.76, 1.88, 4.8, VoltaicSnare, [86, 114, 64], [192, 116, 224]),
    hero!("S04", "Chimekeeper", Support, AncientRuin, false, 4, 2.04, 0.64, 3.92, 1.96, 5.8, VoltaicSnare, [198, 152, 66], [96, 206, 238]),
    hero!("S05", "Ironmedic", Support, SteamForge, true, 4, 1.96, 0.62, 3.84, 1.92, 5.8, NovaBeam, [178, 66, 48], [86, 234, 146]),
    hero!("S06", "Stagspirit", Support, PrimalBeast, false, 4, 2.18, 0.70, 3.94, 2.02, 5.6, VoltaicSnare, [218, 214, 196], [86, 204, 124]),
    hero!("S07", "Tidewitch", Support, DarkBog, false, 4, 1.96, 0.62, 3.86, 1.90, 5.8, FrostLance, [44, 134, 158], [236, 118, 92]),
    hero!("S08", "Chronosand", Support, ScarredHuman, false, 4, 1.92, 0.62, 3.84, 1.92, 5.8, VoltaicSnare, [166, 128, 68], [92, 186, 242]),
    hero!("S09", "Lotusmonk", Support, PrimalBeast, false, 4, 1.94, 0.64, 3.86, 1.94, 2.4, VoltaicSnare, [62, 138, 96], [232, 126, 148]),
    hero!("S10", "Starplate", Support, AncientRuin, false, 4, 2.12, 0.72, 3.78, 1.98, 2.2, VoltaicSnare, [66, 86, 148], [244, 214, 108]),
];

pub fn starter_heroes() -> Vec<&'static HeroSpec> {
    HEROES_50.iter().filter(|h| h.starter_10).collect()
}
