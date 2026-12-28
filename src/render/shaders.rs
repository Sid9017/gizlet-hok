//! Pure-Matte Dota 2 × Storybook Gouache GLSL shaders (Desktop GL 3.3 + GLES 3.0 / WebGL 2).
//!
//! Key visual upgrades driven by real Dota 2 7.42a full-map & AAA MOBA river analysis:
//! - Calm, mature Dota 2 color & value hierarchy (Radiant olive-sage meadow + mossy flagstone/ochre dirt
//!   vs Dire dark volcanic slate + crimson-ash foliage + molten ember cracks)
//! - Wide 4-layer organic feathered road-to-grass blend (zero stiff serrated road edges!)
//! - Capillary wet riverbank pebbles & silt climbing 0.85m above the sunken waterline (`-1.65m`)
//! - Beer-Lambert depth-transparent water (`alpha = 0` at `depth = 0`) with 3 live switchable MOBA styles (`F6`):
//!   `0 = Dota 2 Sunken Misty`, `1 = LoL Painterly Ford`, `2 = HoK Crystal Jade`
//! - Real `2048x2048` 9-tap PCF directional soft shadows + warm flickering stairway brazier lights

use raylib_sys as r;
use std::ffi::CString;

fn glsl_header() -> &'static str {
    if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        "#version 300 es\nprecision highp float;\n"
    } else {
        "#version 330\n"
    }
}

pub fn compile_shader(vs_body: &str, fs_body: &str) -> r::Shader {
    let hdr = glsl_header();
    let vs = CString::new(format!("{hdr}{vs_body}")).expect("shader vs nul");
    let fs = CString::new(format!("{hdr}{fs_body}")).expect("shader fs nul");
    unsafe {
        let sh = r::LoadShaderFromMemory(vs.as_ptr(), fs.as_ptr());
        assert!(sh.id != 0, "Failed to compile matte gouache shader");
        sh
    }
}

// ============================================================================
// 0. SHARED DOTA 2 × GOUACHE MEADOW HARMONY (Terrain + Carpet + 3D Blades)
// ============================================================================

pub const MEADOW_SHARED_GLSL: &str = r#"
const vec2 CAMERA_SIDE = vec2(0.0, 1.0); // level direction from Hero toward MOBA camera (+Z)
const float CARPET = 8.0;                // metres one repeat of the painted blade carpet covers
const float CARPET_HEIGHT = 0.42;        // calm Dota 2 pasture carpet height scale
const float CARPET_HIDES = 0.78;         // cot(52 deg)
const float PLOTS = 48.0;                // metres one repeat of the organic patch map covers

// Style D (Dota 2 x Pure-Matte Storybook Gouache) ground harmony:
// Blue SW = calm sage-emerald pasture; Red NE = warm dry golden-olive steppe grass;
// 22 MOBA stealth bushes = deep forest-emerald / warm dry-reed silhouettes.
vec3 meadowTone(float industry, float isBush) {
    vec3 blueGrass = mix(vec3(0.305, 0.435, 0.195), vec3(0.145, 0.345, 0.175), isBush);
    vec3 redGrass  = mix(vec3(0.455, 0.395, 0.215), vec3(0.385, 0.255, 0.135), isBush);
    return mix(blueGrass, redGrass, industry);
}

// Gentle mature Dota 2 clump-to-sunlit-patch shift (restrained saturation so heroes & VFX pop!)
vec3 meadowPatch(vec3 grass, float tone) {
    return grass * mix(vec3(0.76, 0.86, 0.94), vec3(1.26, 1.18, 1.02), tone);
}

vec3 meadowBlade(float along, float size, vec2 bend, vec2 across) {
    vec2 lean = bend * (0.30 + 0.70 * along);
    vec3 at = vec3(lean.x, 1.0, lean.y) * (along * size * inversesqrt(1.0 + dot(lean, lean)));
    return at + vec3(across.x, 0.0, across.y);
}
"#;

// ============================================================================
// 1. 2048x2048 DIRECTIONAL DEPTH SHADOW PASS (`rt_shadow`)
// ============================================================================

pub const SHADOW_VS: &str = r#"
in vec3 vertexPosition;
uniform mat4 matModel;
uniform mat4 lightVP;
out float vDepth;
void main() {
    vec4 wp = matModel * vec4(vertexPosition, 1.0);
    vec4 lp = lightVP * wp;
    vDepth = lp.z * 0.5 + 0.5;
    gl_Position = lp;
}
"#;

pub const SHADOW_FS: &str = r#"
in float vDepth;
out vec4 finalColor;
vec4 packDepth24(float d) {
    float v = clamp(d, 0.0, 0.999999);
    vec3 enc = fract(v * vec3(1.0, 255.0, 65025.0));
    enc.xy -= enc.yz * (1.0 / 255.0);
    return vec4(enc, 1.0);
}
void main() {
    finalColor = packDepth24(vDepth);
}
"#;

// ============================================================================
// 2. DOTA 2 FEATHERED TERRAIN SHADER (Multi-Layer Road Blend + Wet Bank + PCF)
// ============================================================================

pub const TERRAIN_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor; // r=biome_industry, g=road_wear, b=bush_footprint, a=ao

uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 lightVP;

out vec3 vWorldPos;
out vec3 vWorldNorm;
out vec4 vMask;
out vec4 vLightSpace;

void main() {
    vec4 wp = matModel * vec4(vertexPosition, 1.0);
    vWorldPos = wp.xyz;
    vWorldNorm = normalize(mat3(matModel) * vertexNormal);
    vMask = vertexColor;
    vLightSpace = lightVP * wp;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
"#;

pub const TERRAIN_FS: &str = r#"
in vec3 vWorldPos;
in vec3 vWorldNorm;
in vec4 vMask; // r=industry, g=road_wear, b=bush_footprint, a=ao
in vec4 vLightSpace;

uniform sampler2D texture0;  // tex_meadow_gouache.png
uniform sampler2D uTexStone; // tex_stone_moss_gouache.png
uniform sampler2D uTexCliff; // tex_cliff_strata_gouache.png
uniform sampler2D uTexGold;  // tex_alpine_gold_gouache.png
uniform sampler2D uCarpet;   // painted 3D-blade grass carpet (8m repeat)
uniform sampler2D uPlots;    // organic clump/ragged patch map (48m repeat)
uniform sampler2D uShadow;   // 2048x2048 directional PCF shadow map
uniform vec4 uCamPos;        // xyz=camera, w=time
uniform vec4 uFocus;         // xz=focus target
uniform vec4 uLantern0;      // xyz=nearest brazier pos, w=glow
uniform vec4 uLantern1;      // xyz=2nd nearest brazier pos, w=glow

out vec4 finalColor;

const vec3 SUN_DIR = normalize(vec3(-0.56053, 0.74070, -0.37035));
const float WATER_Y = -1.65;

vec3 sampleDual(sampler2D tex, vec2 uv) {
    vec3 a = texture(tex, uv).rgb;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    vec3 b = texture(tex, rot * uv * 0.47 + vec2(0.37, 0.71)).rgb;
    return mix(a, b, 0.34);
}

vec3 sampleTriplanar(sampler2D tex, vec3 p, vec3 n, float s) {
    vec3 w = pow(abs(n), vec3(4.0));
    w /= max(w.x + w.y + w.z, 0.0001);
    return texture(tex, p.zy * s).rgb * w.x
         + sampleDual(tex, p.xz * s) * w.y
         + texture(tex, p.xy * s).rgb * w.z;
}

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
               mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
    return vnoise(p) * 0.56 + vnoise(p * 2.13 + vec2(3.7, -1.9)) * 0.29 + vnoise(p * 4.51 - vec2(1.4, 2.8)) * 0.15;
}

float unpackDepth(vec4 c) {
    return dot(c.rgb, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0));
}

float sampleShadow(vec3 N) {
    vec3 proj = vLightSpace.xyz / vLightSpace.w;
    proj = proj * 0.5 + 0.5;
    if (proj.x < 0.004 || proj.x > 0.996 || proj.y < 0.004 || proj.y > 0.996 || proj.z > 0.999) {
        return 1.0;
    }
    float ndl = max(dot(N, SUN_DIR), 0.0);
    float bias = max(0.0026 * (1.0 - ndl), 0.00095);
    vec2 texel = vec2(1.55 / 2048.0);
    const vec2 offs[9] = vec2[9](
        vec2( 0.00,  0.00),
        vec2(-0.85, -0.45), vec2( 0.85, -0.45),
        vec2(-0.45,  0.85), vec2( 0.45,  0.85),
        vec2(-1.45,  0.25), vec2( 1.45, -0.25),
        vec2( 0.25, -1.45), vec2(-0.25,  1.45)
    );
    float lit = 0.0;
    for (int i = 0; i < 9; i++) {
        float d = unpackDepth(texture(uShadow, proj.xy + offs[i] * texel));
        lit += (proj.z - bias <= d) ? 1.0 : 0.0;
    }
    return lit / 9.0;
}

vec3 brazierGlow(vec3 pos, float t) {
    vec3 glow = vec3(0.0);
    float flick = 0.92 + 0.08 * sin(t * 5.8 + pos.x * 1.1);
    if (uLantern0.w > 0.01) {
        float d0 = length(pos - uLantern0.xyz);
        float g0 = exp(-d0 * 0.48) * smoothstep(7.2, 0.2, d0) * uLantern0.w;
        glow += vec3(1.00, 0.58, 0.16) * (g0 * 0.65 * flick);
    }
    if (uLantern1.w > 0.01) {
        float d1 = length(pos - uLantern1.xyz);
        float g1 = exp(-d1 * 0.48) * smoothstep(7.2, 0.2, d1) * uLantern1.w;
        glow += vec3(1.00, 0.58, 0.16) * (g1 * 0.58 * flick);
    }
    return glow;
}

void main() {
    vec3 N = normalize(vWorldNorm);
    vec2 p = vWorldPos.xz;
    float industry = vMask.r;
    float roadRaw = vMask.g;
    float bushSoil = vMask.b;
    float bakedAo = mix(0.68, 1.0, vMask.a);

    // 1. Calm mature Dota 2 painted grass-blade carpet (SW Radiant olive-sage vs NE Dire volcanic slate-olive)
    vec2 blade = texture(uCarpet, p / CARPET).rg;
    vec4 plot = texture(uPlots, (p + CAMERA_SIDE * (blade.x * CARPET_HEIGHT * CARPET_HIDES)) / PLOTS);
    vec3 grassPig = meadowPatch(meadowTone(industry, bushSoil), plot.r)
                  * mix(0.88, 1.05, blade.x) * (0.96 + 0.08 * blade.y);

    // Subtle humus shadowing inside all 22 MOBA stealth bush footprints
    grassPig *= mix(1.0, 0.78, bushSoil * 0.68);

    // 2. WIDE, SOFT 4-LAYER DOTA 2 ROAD-TO-GRASS FEATHERING (ZERO abrupt cut edge!)
    // Multi-frequency organic blend: dirt -> patchy dusty clover/moss -> calm pasture over ~3.5m!
    float cloudN = fbm(p * 0.34 + vec2(4.2, -3.1));
    float fineN  = fbm(p * 1.45 - vec2(1.8, 5.4));
    float softWorn = roadRaw + (cloudN - 0.5) * 0.34 + (fineN - 0.5) * 0.16;

    // Layer A: dusty ochre shoulder bleeding gently into the grass (`0.14..0.68`)
    float shoulderMask = smoothstep(0.14, 0.68, softWorn) * step(0.01, roadRaw) * smoothstep(0.55, 0.78, N.y);
    // Layer B: core worn trail / weathered Dota 2 broken flagstones (`0.46..0.84`)
    float coreMask = smoothstep(0.46, 0.84, softWorn) * smoothstep(0.55, 0.78, N.y);

    float brush = dot(sampleDual(texture0, p * 0.14), vec3(0.333));
    float rut = sin((p.x + p.y) * 1.15 + cloudN * 3.5) * 0.5 + 0.5;
    vec3 tStone = sampleDual(uTexStone, p * 0.16);

    // SW Radiant: warm dusty-ochre earth with cart-rut brushwork + weathered broken mossy flagstones on core lanes!
    vec3 radDust = mix(vec3(0.53, 0.45, 0.29), vec3(0.67, 0.57, 0.39), smoothstep(0.20, 0.80, fineN))
                 * (0.84 + 0.30 * brush) * mix(0.92, 1.04, rut);
    // Scattered broken pale flagstone hint in lane center (exact Dota 2 `dota2_mid_river.jpg` look!)
    float flagPatch = smoothstep(0.42, 0.74, vnoise(p * 0.42 + vec2(1.2, -2.5)));
    vec3 radFlag = tStone * vec3(0.76, 0.76, 0.66);
    vec3 radCore = mix(radDust, radFlag, flagPatch * 0.44);

    // Style D Red Steam-Forge Bank: warm packed ash-clay & sandstone earth (`style_d` upper-right!)
    // harmonizing seamlessly with terracotta brick retaining walls & oxidized iron abutments!
    vec3 direAsh = mix(vec3(0.49, 0.41, 0.32), vec3(0.62, 0.52, 0.41), smoothstep(0.20, 0.80, fineN))
                 * (0.84 + 0.30 * brush) * mix(0.92, 1.04, rut);
    vec3 direSlate = tStone * vec3(0.64, 0.56, 0.49);
    vec3 direCore = mix(direAsh, direSlate, flagPatch * 0.34);

    // Subtle warm molten-ember ground fissures strictly near the Red Ancient furnace core
    float direBaseDist = length(p - vec2(76.5, -76.5));
    float fissureA = 1.0 - smoothstep(0.0, 0.025, abs(fbm(p * 0.26 + vec2(1.7, -2.3)) - 0.50));
    float fissureB = 1.0 - smoothstep(0.0, 0.020, abs(fbm(p * 0.42 - vec2(4.1, 1.9)) - 0.50));
    float emberCrack = max(fissureA, fissureB * 0.75) * smoothstep(0.48, 0.74, cloudN)
                     * (1.0 - smoothstep(5.5, 15.0, direBaseDist)) * industry;

    vec3 shoulderEarth = mix(radDust * 0.88, direAsh * 0.88, industry);
    vec3 coreRoad = mix(radCore, direCore, industry);

    // Smooth 2-stage feather: grass -> dusty mossy shoulder (66% soft cloud) -> worn core path
    vec3 albedo = mix(grassPig, shoulderEarth, shoulderMask * 0.66);
    albedo = mix(albedo, coreRoad, coreMask * 0.90);

    // 3. Sculpted Riverbank Cliff Faces & Canyon Walls (triplanar matte gouache rock strata!)
    vec3 tCliff = sampleTriplanar(uTexCliff, vWorldPos, N, 0.13);
    float strataN = vnoise(p * 0.35 + vec2(vWorldPos.y * 0.35, -vWorldPos.y * 0.22));
    float cliffMask = smoothstep(0.84, 0.62, N.y + (strataN - 0.5) * 0.08) * (1.0 - coreMask * 0.45);
    vec3 cliffTint = mix(vec3(0.60, 0.63, 0.59), vec3(0.49, 0.46, 0.44), industry);
    albedo = mix(albedo, tCliff * cliffTint * 1.10, cliffMask);

    // 4. STYLE D CAPILLARY WET RIVERBANK & SUBMERGED COBBLESTONE RIVERBED (`WATER_Y = -1.65`)
    float wetHeight = vWorldPos.y - WATER_Y;
    float wetWave = (fbm(p * 0.85) - 0.5) * 0.28;
    float capillaryWet = 1.0 - smoothstep(-0.10, 0.88, wetHeight + wetWave);
    float submerged = 1.0 - smoothstep(-0.35, 0.18, wetHeight + wetWave * 0.5);

    // Warm-brown & cool-slate smooth river cobbles clearly visible beneath the transparent shallow shore!
    float cobble = vnoise(p * 2.9) * 0.55 + vnoise(p * 6.8) * 0.45;
    vec3 wetSilt = mix(vec3(0.30, 0.27, 0.21), vec3(0.27, 0.24, 0.21), industry);
    vec3 wetPebble = mix(vec3(0.40, 0.41, 0.36), vec3(0.36, 0.35, 0.33), industry);
    vec3 riverBed = mix(wetSilt, wetPebble, smoothstep(0.34, 0.72, cobble)) * (0.80 + 0.34 * tStone);

    albedo *= mix(1.0, 0.66, capillaryWet * 0.70);
    albedo = mix(albedo, riverBed, submerged * 0.88);

    // 5. Real 2048x2048 9-tap PCF Directional Soft Shadows + Warm Stairway Braziers
    float sunVis = sampleShadow(N);
    float ndl = dot(N, SUN_DIR);
    float lit = smoothstep(-0.14, 0.30, ndl) * sunVis;
    float topSun = smoothstep(0.48, 0.84, ndl) * sunVis;
    vec3 shadowTint = mix(vec3(0.46, 0.58, 0.66), vec3(0.45, 0.52, 0.60), industry);
    vec3 sunTint = mix(vec3(1.02, 0.99, 0.91), vec3(1.00, 0.96, 0.89), industry);
    vec3 light = mix(shadowTint, sunTint, lit);
    light = mix(light, vec3(1.08, 1.05, 0.96), topSun * 0.18);

    vec3 glow = brazierGlow(vWorldPos, uCamPos.w);
    vec3 color = albedo * light * bakedAo + albedo * glow + vec3(1.25, 0.38, 0.08) * emberCrack;

    // Gentle Dota 2 atmospheric valley depth mist inside sunken river gorge & far horizon
    float gorgeFog = (1.0 - smoothstep(-1.85, -0.35, vWorldPos.y)) * 0.18;
    vec3 gorgeTint = vec3(0.38, 0.56, 0.58);
    color = mix(color, gorgeTint, gorgeFog);

    float dist = length(p - uFocus.xz);
    float haze = smoothstep(76.0, 190.0, dist) * 0.38;
    vec3 mistCol = mix(vec3(0.60, 0.74, 0.75), vec3(0.46, 0.52, 0.58), industry * 0.65);
    color = mix(color, mistCol, haze);

    finalColor = vec4(color, 1.0);
}
"#;

// ============================================================================
// 3. PURE-MATTE PROP & ARCHITECTURAL SHADER (Cycles AO + 9-Tap PCF + Braziers)
// ============================================================================

pub const PROP_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor;

uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 lightVP;

out vec3 vWorldPos;
out vec3 vWorldNorm;
out vec3 vLocalPos;
out vec2 vUv;
out vec4 vVertCol;
out vec4 vLightSpace;

void main() {
    vec4 wp = matModel * vec4(vertexPosition, 1.0);
    vWorldPos = wp.xyz;
    vWorldNorm = normalize(mat3(matModel) * vertexNormal);
    vLocalPos = vertexPosition;
    vUv = vertexTexCoord;
    vVertCol = vertexColor;
    vLightSpace = lightVP * wp;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
"#;

pub const PROP_FS: &str = r#"
in vec3 vWorldPos;
in vec3 vWorldNorm;
in vec3 vLocalPos;
in vec2 vUv;
in vec4 vVertCol;
in vec4 vLightSpace;

uniform sampler2D texture0; // Per-prop Cycles Gouache Bake (RGB=delighted albedo, A=Cycles AO)
uniform sampler2D uShadow;  // 2048x2048 directional PCF shadow map
uniform vec4 uTint;         // rgb=tint, a=alpha
uniform vec4 uParams;       // x=matClass (0=stone/brick, 1=wood, 2=foliage, 3=emissive), y=hasTex, z=focusX, w=focusZ
uniform vec4 uLantern0;     // xyz=nearest brazier pos, w=glow
uniform vec4 uLantern1;     // xyz=2nd nearest brazier pos, w=glow

out vec4 finalColor;

const vec3 SUN_DIR = normalize(vec3(-0.56053, 0.74070, -0.37035));

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
               mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), f.x), f.y);
}
float unpackDepth(vec4 c) {
    return dot(c.rgb, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0));
}
float sampleShadow(vec3 N) {
    vec3 proj = vLightSpace.xyz / vLightSpace.w;
    proj = proj * 0.5 + 0.5;
    if (proj.x < 0.004 || proj.x > 0.996 || proj.y < 0.004 || proj.y > 0.996 || proj.z > 0.999) {
        return 1.0;
    }
    float ndl = max(dot(N, SUN_DIR), 0.0);
    float bias = max(0.0028 * (1.0 - ndl), 0.00105);
    vec2 texel = vec2(1.55 / 2048.0);
    const vec2 offs[9] = vec2[9](
        vec2( 0.00,  0.00),
        vec2(-0.85, -0.45), vec2( 0.85, -0.45),
        vec2(-0.45,  0.85), vec2( 0.45,  0.85),
        vec2(-1.45,  0.25), vec2( 1.45, -0.25),
        vec2( 0.25, -1.45), vec2(-0.25,  1.45)
    );
    float lit = 0.0;
    for (int i = 0; i < 9; i++) {
        float d = unpackDepth(texture(uShadow, proj.xy + offs[i] * texel));
        lit += (proj.z - bias <= d) ? 1.0 : 0.0;
    }
    return lit / 9.0;
}

void main() {
    int matClass = int(uParams.x + 0.5);
    bool hasTex = uParams.y > 0.5;
    vec3 N = normalize(vWorldNorm);

    vec3 albedo = uTint.rgb * vVertCol.rgb;
    float ao = 1.0;

    if (hasTex) {
        vec4 gTex = texture(texture0, vUv);
        albedo *= gTex.rgb;
        if (matClass == 0) {
            float iv = vnoise(vWorldPos.xz * 0.65 + vec2(vWorldPos.y * 0.4));
            albedo *= mix(0.95, 1.05, iv);
            ao = mix(0.64, 1.0, gTex.a) * mix(0.84, 1.0, smoothstep(0.0, 0.22, vLocalPos.y));
        } else if (matClass == 1) {
            ao = mix(0.62, 1.0, gTex.a);
        } else if (matClass == 2) {
            N = normalize(mix(N, vec3(0.0, 1.0, 0.0), 0.58));
            ao = mix(0.80, 1.04, gTex.a);
        }
    } else {
        float brush = vnoise(vWorldPos.xz * 1.4 + vec2(vWorldPos.y * 1.1));
        albedo *= mix(0.90, 1.08, brush);
        ao = mix(0.76, 1.0, smoothstep(0.0, 0.45, vLocalPos.y));
        if (matClass == 2) {
            N = normalize(mix(N, vec3(0.0, 1.0, 0.0), 0.55));
        }
    }

    vec3 color;
    if (matClass == 3) {
        float fres = pow(1.0 - max(dot(N, vec3(0.0, 0.7, 0.7)), 0.0), 2.0);
        color = albedo * (1.22 + 0.35 * fres);
    } else {
        float shadow = sampleShadow(N);
        float ndl = dot(N, SUN_DIR);
        float lit = (matClass == 2)
            ? smoothstep(-0.26, 0.36, ndl) * mix(0.55, 1.0, shadow)
            : smoothstep(-0.14, 0.30, ndl) * shadow;
        float topSun = smoothstep(0.48, 0.84, ndl) * shadow;
        vec3 light = mix(vec3(0.42, 0.54, 0.66), vec3(1.01, 0.98, 0.90), lit);
        light = mix(light, vec3(1.10, 1.06, 0.94), topSun * 0.24);

        vec3 glow = vec3(0.0);
        if (uLantern0.w > 0.01) {
            float d0 = length(vWorldPos - uLantern0.xyz);
            glow += vec3(1.00, 0.58, 0.16) * (exp(-d0 * 0.55) * smoothstep(6.0, 0.1, d0) * uLantern0.w * 0.55);
            glow += vec3(1.45, 0.78, 0.18) * (exp(-d0 * 4.2) * smoothstep(0.7, 0.05, d0) * uLantern0.w);
        }
        if (uLantern1.w > 0.01) {
            float d1 = length(vWorldPos - uLantern1.xyz);
            glow += vec3(1.00, 0.58, 0.16) * (exp(-d1 * 0.55) * smoothstep(6.0, 0.1, d1) * uLantern1.w * 0.50);
            glow += vec3(1.45, 0.78, 0.18) * (exp(-d1 * 4.2) * smoothstep(0.7, 0.05, d1) * uLantern1.w);
        }
        color = albedo * light * ao + albedo * glow;
    }

    float dist = length(vWorldPos.xz - uParams.zw);
    float haze = smoothstep(78.0, 190.0, dist) * 0.35;
    color = mix(color, vec3(0.58, 0.70, 0.72), haze);

    finalColor = vec4(color, uTint.a * vVertCol.a);
}
"#;

// ============================================================================
// 4. ZERO-STIFFNESS MOBA RIVER SHADER (Beer-Lambert Soft Shore + 3 Styles!)
// ============================================================================

pub const WATER_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor; // r=encoded depth (0..1 -> 0..1.2m), g=is_waterfall

uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 lightVP;
uniform float uTime;

out vec3 vWorldPos;
out vec2 vUv;
out vec4 vInfo;
out vec4 vLightSpace;

void main() {
    vec3 p = vertexPosition;
    float depth = vertexColor.r * 1.2;
    if (vertexColor.g < 0.5) {
        p.y += sin(p.x * 0.52 + p.z * 0.41 - uTime * 1.65) * 0.018 * smoothstep(0.05, 0.45, depth);
    }
    vec4 wp = matModel * vec4(p, 1.0);
    vWorldPos = wp.xyz;
    vUv = vertexTexCoord;
    vInfo = vec4(depth, vertexColor.g, vertexColor.b, vertexColor.a);
    vLightSpace = lightVP * wp;
    gl_Position = mvp * vec4(p, 1.0);
}
"#;

pub const WATER_FS: &str = r#"
in vec3 vWorldPos;
in vec2 vUv;
in vec4 vInfo; // x=true water depth in metres, y=is_waterfall
in vec4 vLightSpace;

uniform sampler2D uShadow;
uniform float uTime;
uniform vec4 uFocus; // xz = focus, y = river_style (0=Dota2 Misty, 1=LoL Painterly, 2=HoK Crystal Jade)

out vec4 finalColor;

float hash21(vec2 p) {
    p = fract(p * vec2(127.1, 311.7));
    p += dot(p, p + 34.5);
    return fract(p.x * p.y);
}
float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
               mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
    return vnoise(p) * 0.56 + vnoise(p * 2.1 + vec2(2.7, -1.5)) * 0.29 + vnoise(p * 4.3 - vec2(1.1, 3.4)) * 0.15;
}
float waterShadow(vec2 sway) {
    vec3 proj = vLightSpace.xyz / vLightSpace.w;
    proj = proj * 0.5 + 0.5;
    if (proj.x < 0.004 || proj.x > 0.996 || proj.y < 0.004 || proj.y > 0.996 || proj.z > 0.999) {
        return 1.0;
    }
    float d = dot(texture(uShadow, proj.xy + sway).rgb, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0));
    return (proj.z - 0.0022 <= d) ? 1.0 : 0.0;
}

void main() {
    float depth = vInfo.x;
    bool isFall = vInfo.y > 0.5;

    if (isFall) {
        float streak = vnoise(vec2(vUv.x * 14.0, vUv.y * 5.0 - uTime * 2.4));
        float streak2 = vnoise(vec2(vUv.x * 26.0 + 3.1, vUv.y * 9.0 - uTime * 3.6));
        float foam = smoothstep(0.55, 0.86, streak * 0.65 + streak2 * 0.35);
        float splash = smoothstep(0.76, 1.0, vUv.y) * 0.90;
        vec3 col = mix(vec3(0.24, 0.64, 0.70), vec3(0.92, 0.97, 0.98), clamp(foam * 0.72 + splash, 0.0, 1.0));
        finalColor = vec4(col, 0.88);
        return;
    }

    // Dual-layer flow-warped coordinates flowing SE along the diagonal river
    vec2 flowA = vWorldPos.xz * 0.28 + vec2(-uTime * 0.10, -uTime * 0.10);
    vec2 flowB = vWorldPos.xz * 0.54 + vec2(-uTime * 0.15, -uTime * 0.07) + vec2(3.1, -2.4);
    float n1 = fbm(flowA * 1.4);
    float n2 = fbm(flowB * 1.8);
    float sunVis = waterShadow(vec2(n1 - 0.5, n2 - 0.5) * 0.0026);

    // Organic noise-perturbed depth so shoreline NEVER follows a straight mesh triangle edge!
    float softDepth = depth + (n1 - 0.5) * 0.14;
    if (softDepth <= 0.002) {
        discard;
    }

    int style = int(uFocus.y + 0.5);
    vec3 col;
    float alpha;

    if (style == 0) {
        // ====================================================================
        // STYLE 0 (LOCKED DEFAULT — STYLE D): DOTA 2 × GOUACHE MISTY JADE-TEAL GORGE
        // Beer-Lambert exponential transparency exposes warm-slate cobbles at shore + cool valley mist!
        // ====================================================================
        float beer = 1.0 - exp(-2.7 * softDepth);
        vec3 shallowCol = vec3(0.19, 0.42, 0.44);
        vec3 deepCol    = vec3(0.09, 0.25, 0.30);
        col = mix(shallowCol, deepCol, smoothstep(0.08, 0.84, beer));

        // Soft painterly water current gleam
        float ripple = smoothstep(0.55, 0.82, n1 * 0.52 + n2 * 0.48);
        col += vec3(0.09, 0.18, 0.19) * ripple * mix(0.28, 0.92, sunVis);
        col *= mix(0.75, 1.0, sunVis);

        // Delicate broken shoreline foam whispers hugging wet stones & stairs
        float shoreBand = smoothstep(0.015, 0.08, softDepth) * (1.0 - smoothstep(0.08, 0.22, softDepth));
        float wispyFoam = shoreBand * smoothstep(0.44, 0.76, n2) * 0.48;
        col = mix(col, vec3(0.76, 0.86, 0.86), wispyFoam);

        // Signature Style D drifting pale-teal valley mist hovering softly over deeper water
        float mistN = fbm(vWorldPos.xz * 0.11 + vec2(uTime * 0.045, -uTime * 0.032));
        float mist = smoothstep(0.42, 0.78, mistN) * smoothstep(0.18, 0.62, softDepth) * 0.38;
        col = mix(col, vec3(0.64, 0.78, 0.80), mist);

        // Smooth transparent shore (0.0 right at waterline!)
        alpha = smoothstep(0.0, 0.28, softDepth) * mix(0.20, 0.88, beer);
    } else if (style == 1) {
        // ====================================================================
        // STYLE 1: LEAGUE OF LEGENDS PAINTERLY SHALLOW FORD
        // Bright stylized turquoise shallows + hand-painted swirling caustics & curling white foam arcs!
        // ====================================================================
        float beer = 1.0 - exp(-2.4 * softDepth);
        vec3 shallowCol = vec3(0.22, 0.66, 0.70);
        vec3 deepCol    = vec3(0.08, 0.38, 0.56);
        col = mix(shallowCol, deepCol, smoothstep(0.08, 0.84, beer));

        float caustic = smoothstep(0.54, 0.80, n1 * 0.55 + n2 * 0.45);
        col += vec3(0.22, 0.36, 0.36) * caustic * mix(0.35, 1.0, sunVis) * mix(0.90, 0.35, beer);
        col *= mix(0.80, 1.0, sunVis);

        float shoreArc = smoothstep(0.015, 0.06, softDepth) * (1.0 - smoothstep(0.06, 0.19, softDepth));
        float innerArc = smoothstep(0.18, 0.24, softDepth) * (1.0 - smoothstep(0.24, 0.34, softDepth)) * smoothstep(0.48, 0.74, n2);
        float foam = clamp(shoreArc * (0.55 + 0.45 * smoothstep(0.35, 0.70, n2)) + innerArc * 0.55, 0.0, 0.92);
        col = mix(col, vec3(0.92, 0.98, 0.99), foam);

        alpha = smoothstep(0.0, 0.20, softDepth) * mix(0.34, 0.88, beer);
    } else {
        // ====================================================================
        // STYLE 2: HONOR OF KINGS LUMINOUS CRYSTAL JADE STREAM
        // Crystal-clear emerald-jade shallows -> rich jewel jade-teal center + sunlit concentric ripple glints!
        // ====================================================================
        float beer = 1.0 - exp(-2.2 * softDepth);
        vec3 shallowCol = vec3(0.24, 0.76, 0.64);
        vec3 deepCol    = vec3(0.06, 0.44, 0.48);
        col = mix(shallowCol, deepCol, smoothstep(0.10, 0.85, beer));

        float glint = smoothstep(0.64, 0.86, n1 * 0.45 + n2 * 0.55);
        col += vec3(0.34, 0.50, 0.44) * glint * sunVis;
        col *= mix(0.82, 1.0, sunVis);

        float rippleRing = sin(softDepth * 30.0 - uTime * 2.4) * 0.5 + 0.5;
        float rimBand = smoothstep(0.02, 0.11, softDepth) * (1.0 - smoothstep(0.11, 0.36, softDepth));
        col = mix(col, vec3(0.88, 0.98, 0.93), rimBand * rippleRing * 0.55);

        alpha = smoothstep(0.0, 0.24, softDepth) * mix(0.24, 0.86, beer);
    }

    float dist = length(vWorldPos.xz - uFocus.xz);
    float haze = smoothstep(78.0, 190.0, dist) * 0.34;
    col = mix(col, vec3(0.56, 0.70, 0.72), haze);

    finalColor = vec4(col, clamp(alpha, 0.0, 0.92));
}
"#;

// ============================================================================
// 5. FULLSCREEN GOUACHE `vivid()` + OPTIONAL SUBTLE WIDE-ANGLE BARREL LENS PASS
// ============================================================================

pub const POST_VS: &str = r#"
out vec2 vUv;
void main() {
    vUv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
    gl_Position = vec4(vUv * 2.0 - 1.0, 0.0, 1.0);
}
"#;

pub const POST_FS: &str = r#"
in vec2 vUv;
uniform sampler2D uSceneColor;
uniform vec4 uLens; // x = barrel k (0.0 off, ~0.022 subtle wide-angle), y = zoom fit scale, z = aspect

out vec4 finalColor;

// Balanced Dota 2 × Storybook Gouache tone lift (rich atmospheric depth without blowing out or neon-oversaturating!)
vec3 vivid(vec3 c) {
    c *= 1.24 - 0.26 * c;
    return mix(vec3(dot(c, vec3(0.30, 0.59, 0.11))), c, 1.08);
}

void main() {
    vec2 uv = vUv;
    float k = uLens.x;
    if (k > 0.0001) {
        vec2 p = vUv * 2.0 - 1.0;
        vec2 pa = vec2(p.x * uLens.z, p.y);
        float r2 = dot(pa, pa);
        uv = (p * (1.0 + k * r2) * uLens.y) * 0.5 + 0.5;
    }
    vec3 col = texture(uSceneColor, clamp(uv, vec2(0.001), vec2(0.999))).rgb;

    // Subtle cinematic vignette grounding the MOBA play space
    vec2 centered = (vUv - 0.5) * vec2(1.0, 0.85);
    col *= 1.0 - 0.09 * smoothstep(0.48, 0.98, length(centered));

    finalColor = vec4(vivid(col), 1.0);
}
"#;
