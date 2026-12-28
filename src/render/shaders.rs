//! Pure-Matte Storybook Gouache GLSL shaders (Desktop GL 3.3 + GLES 3.0 / WebGL 2).
//!
//! Directly follows `Sid9017/element`'s `style_bible.json` & `gouache.rs` lighting discipline:
//! - ZERO specular reflection on matte earth, grass, stone, wood, brick, and oxidized cast-iron
//! - Warm sunlit key (`SUN_DIR = normalize(-0.56, 0.74, -0.37)`) + cool cerulean shadow tint
//! - Cycles baked AO read from `<prop>_rgba.png` alpha channel
//! - Zelda BotW normal-transfer on foliage/reeds (`mix(N, up, 0.58)`)
//! - Wind-swaying grass + real-time hero-foot radial grass parting inside 22 stealth bushes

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
// 1. TERRAIN SHADER (SW Primal Nature Meadow vs NE Steam-Forge Scorched Earth)
// ============================================================================

pub const TERRAIN_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor; // r=biome_industry, g=lane_road, b=bush_footprint, a=ao

uniform mat4 mvp;
uniform mat4 matModel;

out vec3 vWorldPos;
out vec3 vWorldNorm;
out vec4 vMask;

void main() {
    vec4 wp = matModel * vec4(vertexPosition, 1.0);
    vWorldPos = wp.xyz;
    vWorldNorm = normalize(mat3(matModel) * vertexNormal);
    vMask = vertexColor;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
"#;

pub const TERRAIN_FS: &str = r#"
in vec3 vWorldPos;
in vec3 vWorldNorm;
in vec4 vMask; // r=industry, g=road, b=bush_soil, a=ao

uniform sampler2D texture0;  // tex_meadow_gouache.png
uniform sampler2D uTexStone; // tex_stone_moss_gouache.png
uniform sampler2D uTexCliff; // tex_cliff_strata_gouache.png
uniform sampler2D uTexGold;  // tex_alpine_gold_gouache.png
uniform vec4 uCamPos;        // xyz=camera, w=time
uniform vec4 uFocus;         // xz=focus target

out vec4 finalColor;

const vec3 SUN_DIR = normalize(vec3(-0.56053, 0.74070, -0.37035));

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

void main() {
    vec3 N = normalize(vWorldNorm);
    float industry = vMask.r;
    float road = vMask.g;
    float bushSoil = vMask.b;
    float bakedAo = mix(0.62, 1.0, vMask.a);

    vec3 tMeadow = sampleDual(texture0, vWorldPos.xz * 0.085);
    vec3 tStone  = sampleDual(uTexStone, vWorldPos.xz * 0.11);
    vec3 tGold   = sampleDual(uTexGold, vWorldPos.xz * 0.085);
    vec3 tCliff  = sampleTriplanar(uTexCliff, vWorldPos, N, 0.095);

    float patchN = vnoise(vWorldPos.xz * 0.075 + vec2(2.3, -4.1));
    float detailN = vnoise(vWorldPos.xz * 0.38);

    // Blue SW Primal Nature ground: lush emerald gouache meadow + weathered mossy flagstone lanes
    vec3 blueGrass = mix(vec3(0.32, 0.56, 0.21), vec3(0.49, 0.72, 0.28), patchN) * (0.68 + 0.55 * tMeadow);
    vec3 blueRoad  = mix(vec3(0.66, 0.62, 0.50), vec3(0.56, 0.59, 0.53), detailN) * (0.72 + 0.52 * tStone);
    vec3 blueBase  = mix(blueGrass, blueRoad, road);

    // Red NE Steam-Forge ground: warm forged ochre / slag earth + terracotta brick-iron lanes
    vec3 redEarth  = mix(vec3(0.58, 0.41, 0.25), vec3(0.71, 0.52, 0.30), patchN) * (0.68 + 0.54 * tGold);
    vec3 redRoad   = mix(vec3(0.60, 0.30, 0.23), vec3(0.46, 0.36, 0.32), detailN) * (0.72 + 0.52 * tStone);
    vec3 redBase   = mix(redEarth, redRoad, road);

    vec3 albedo = mix(blueBase, redBase, industry);

    // Darken mossy/humus soil cleanly under all 22 MOBA stealth tall-grass bushes so silhouettes read crisply
    vec3 bushBedCol = mix(vec3(0.16, 0.34, 0.18), vec3(0.36, 0.25, 0.16), industry);
    albedo = mix(albedo, bushBedCol, bushSoil * 0.62);

    // Steep cliff faces & outer canyon walls: triplanar gouache strata (moss-grey SW vs slag-basalt NE)
    float slope = 1.0 - smoothstep(0.64, 0.88, N.y);
    vec3 cliffTint = mix(vec3(0.60, 0.66, 0.62), vec3(0.52, 0.36, 0.31), industry);
    albedo = mix(albedo, tCliff * cliffTint * 1.25, slope);

    // Wet shoreline darkening near central jade river (WATER_SURFACE_Y = -0.18)
    float wet = 1.0 - smoothstep(-0.35, 0.28, vWorldPos.y);
    vec3 wetSand = mix(vec3(0.24, 0.42, 0.40), vec3(0.32, 0.34, 0.32), industry);
    albedo = mix(albedo, wetSand, wet * 0.72);

    // Pure-Matte Storybook Gouache directional lighting (ZERO specular!)
    float ndl = dot(N, SUN_DIR);
    float lit = smoothstep(-0.18, 0.42, ndl);
    float topSun = smoothstep(0.55, 0.90, ndl);
    vec3 light = mix(vec3(0.45, 0.59, 0.72), vec3(1.03, 0.99, 0.90), lit);
    light = mix(light, vec3(1.11, 1.07, 0.94), topSun * 0.22);

    // Soft painterly cloud-canopy dapple across valley
    float cloud = vnoise(vWorldPos.xz * 0.032 + vec2(uCamPos.w * 0.015, -uCamPos.w * 0.010));
    light *= mix(0.91, 1.04, smoothstep(0.30, 0.75, cloud));

    vec3 color = albedo * light * bakedAo;

    // Gentle storybook horizon mist beyond playable 64m rim
    float dist = length(vWorldPos.xz - uFocus.xz);
    float haze = smoothstep(66.0, 148.0, dist) * 0.42;
    vec3 mistCol = mix(vec3(0.69, 0.85, 0.84), vec3(0.84, 0.76, 0.70), industry * 0.55);
    color = mix(color, mistCol, haze);

    finalColor = vec4(color, 1.0);
}
"#;

// ============================================================================
// 2. PURE-MATTE PROP & ARCHITECTURAL SHADER (Cycles AO in texture0.a)
// ============================================================================

pub const PROP_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor;

uniform mat4 mvp;
uniform mat4 matModel;

out vec3 vWorldPos;
out vec3 vWorldNorm;
out vec3 vLocalPos;
out vec2 vUv;
out vec4 vVertCol;

void main() {
    vec4 wp = matModel * vec4(vertexPosition, 1.0);
    vWorldPos = wp.xyz;
    vWorldNorm = normalize(mat3(matModel) * vertexNormal);
    vLocalPos = vertexPosition;
    vUv = vertexTexCoord;
    vVertCol = vertexColor;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
"#;

pub const PROP_FS: &str = r#"
in vec3 vWorldPos;
in vec3 vWorldNorm;
in vec3 vLocalPos;
in vec2 vUv;
in vec4 vVertCol;

uniform sampler2D texture0; // Per-prop Cycles Gouache Bake (RGB=albedo, A=AO)
uniform vec4 uTint;         // rgb=tint, a=alpha
uniform vec4 uParams;       // x=matClass (0=stone/brick, 1=wood, 2=foliage, 3=emissive), y=hasTex, z=focusX, w=focusZ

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
            ao = mix(0.66, 1.0, gTex.a) * mix(0.84, 1.0, smoothstep(0.0, 0.22, vLocalPos.y));
        } else if (matClass == 1) {
            ao = mix(0.64, 1.0, gTex.a);
        } else if (matClass == 2) {
            // Zelda BotW Normal Transfer for soft sunlit storybook trees & tall reeds
            N = normalize(mix(N, vec3(0.0, 1.0, 0.0), 0.58));
            ao = mix(0.84, 1.04, gTex.a);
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
        // Emissive storybook crystal / furnace core
        float fres = pow(1.0 - max(dot(N, vec3(0.0, 0.7, 0.7)), 0.0), 2.0);
        color = albedo * (1.22 + 0.35 * fres);
    } else {
        float ndl = dot(N, SUN_DIR);
        float lit = (matClass == 2) ? smoothstep(-0.28, 0.38, ndl) : smoothstep(-0.14, 0.34, ndl);
        float topSun = smoothstep(0.48, 0.85, ndl);
        vec3 light = mix(vec3(0.44, 0.58, 0.72), vec3(1.03, 0.99, 0.91), lit);
        light = mix(light, vec3(1.12, 1.08, 0.95), topSun * 0.25);
        color = albedo * light * ao;
    }

    float dist = length(vWorldPos.xz - uParams.zw);
    float haze = smoothstep(68.0, 155.0, dist) * 0.38;
    color = mix(color, vec3(0.72, 0.85, 0.85), haze);

    finalColor = vec4(color, uTint.a * vVertCol.a);
}
"#;

// ============================================================================
// 3. CENTRAL JADE RIVER & WATERFALL SHADER (Caustics + Hand-Drawn Foam)
// ============================================================================

pub const WATER_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor; // r=depth (0..1), g=is_waterfall

uniform mat4 mvp;
uniform mat4 matModel;
uniform float uTime;

out vec3 vWorldPos;
out vec2 vUv;
out vec4 vInfo;

void main() {
    vec3 p = vertexPosition;
    if (vertexColor.g < 0.5) {
        p.y += sin(p.x * 0.45 + p.z * 0.35 - uTime * 1.9) * 0.025 * vertexColor.r;
    }
    vec4 wp = matModel * vec4(p, 1.0);
    vWorldPos = wp.xyz;
    vUv = vertexTexCoord;
    vInfo = vertexColor;
    gl_Position = mvp * vec4(p, 1.0);
}
"#;

pub const WATER_FS: &str = r#"
in vec3 vWorldPos;
in vec2 vUv;
in vec4 vInfo; // r=depth, g=is_waterfall

uniform float uTime;
uniform vec4 uFocus;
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

void main() {
    float depth = vInfo.r;
    bool isFall = vInfo.g > 0.5;

    if (isFall) {
        float streak = vnoise(vec2(vUv.x * 14.0, vUv.y * 5.0 - uTime * 2.4));
        float streak2 = vnoise(vec2(vUv.x * 26.0 + 3.1, vUv.y * 9.0 - uTime * 3.6));
        float foam = smoothstep(0.55, 0.86, streak * 0.65 + streak2 * 0.35);
        float splash = smoothstep(0.80, 1.0, vUv.y) * 0.85;
        vec3 col = mix(vec3(0.28, 0.78, 0.86), vec3(0.95, 0.99, 1.0), clamp(foam * 0.75 + splash, 0.0, 1.0));
        finalColor = vec4(col, 0.90);
        return;
    }

    vec2 flowUv = vWorldPos.xz * 0.32 + vec2(-uTime * 0.14, -uTime * 0.14);
    float n1 = vnoise(flowUv * 1.8);
    float n2 = vnoise(flowUv * 3.3 + vec2(uTime * 0.18, -uTime * 0.12));

    vec3 shallowCol = vec3(0.32, 0.84, 0.85);
    vec3 deepCol    = vec3(0.09, 0.52, 0.72);
    vec3 col = mix(shallowCol, deepCol, smoothstep(0.08, 0.85, depth));

    // Silky storybook curved light-pool caustics
    float caustic = smoothstep(0.62, 0.84, n1 * 0.55 + n2 * 0.45);
    col += vec3(0.20, 0.34, 0.32) * caustic * mix(0.75, 0.25, depth);

    // Crisp hand-drawn white shoreline foam along both banks
    float edge = depth + (n1 - 0.5) * 0.09;
    float shoreFoam = 1.0 - smoothstep(0.02, 0.13, edge);
    float innerRipple = (1.0 - smoothstep(0.015, 0.055, abs(edge - 0.22))) * 0.45 * smoothstep(0.45, 0.75, n2);
    float foam = clamp(shoreFoam * 0.92 + innerRipple, 0.0, 1.0);
    col = mix(col, vec3(0.95, 0.99, 1.00), foam);

    float dist = length(vWorldPos.xz - uFocus.xz);
    float haze = smoothstep(72.0, 150.0, dist) * 0.34;
    col = mix(col, vec3(0.70, 0.86, 0.86), haze);

    finalColor = vec4(col, mix(0.76, 0.94, smoothstep(0.0, 0.45, depth)));
}
"#;

// ============================================================================
// 4. WIND-SWAYING MEADOW & 22 TALL-GRASS STEALTH BUSH BLADE SHADER
// ============================================================================

pub const GRASS_VS: &str = r#"
in vec3 vertexPosition; // world position in still air
in vec2 vertexTexCoord; // x = along (0 at root, 1 at tip), y = blade_height_m
in vec3 vertexNormal;   // root.x, phase_seed, root.z
in vec4 vertexColor;    // base blade gouache rgb, a = is_stealth_bush (0 or 1)

uniform mat4 mvp;
uniform float uTime;
uniform vec4 uHeroPos;  // xyz = hero pos, w = hero parting radius (1.45m; 0 if hidden from enemy)

out vec3 vColor;
out float vAlong;
out float vStealth;

void main() {
    float along = vertexTexCoord.x;
    float h = vertexTexCoord.y;
    vec2 root = vec2(vertexNormal.x, vertexNormal.z);
    float seed = vertexNormal.y;

    // Broad slow storybook wind waves matching `element/src/bin/hero3d/meadow.vert`
    const vec2 WIND = vec2(-0.80, -0.60);
    const vec2 CROSS = vec2(0.60, -0.80);
    float swell = sin(dot(root, WIND) * 0.42 - uTime * 1.15 + 1.3 * sin(dot(root, CROSS) * 0.19 + uTime * 0.25));
    float ripple = sin(dot(root, WIND) * 1.45 + seed * 6.28 - uTime * 2.1);
    vec2 sway = WIND * (0.10 + 0.12 * swell) + CROSS * (0.045 * ripple);

    // Real-time hero-foot grass parting (tall stealth blades bend aside smoothly as hero enters!)
    vec2 away = root - uHeroPos.xz;
    float dist = length(away);
    float pushR = uHeroPos.w;
    vec2 part = vec2(0.0);
    float squash = 0.0;
    if (pushR > 0.05 && dist < pushR) {
        float k = 1.0 - smoothstep(0.15, pushR, dist);
        vec2 dir = dist > 0.02 ? (away / dist) : vec2(1.0, 0.0);
        part = dir * (k * 0.85);
        squash = k * 0.34;
    }

    vec3 p = vertexPosition;
    float bend = along * along;
    p.xz += (sway * h * 0.55 + part * h * 0.65) * bend;
    p.y -= squash * h * 0.42 * along;

    // Painterly root-to-tip lighting & subtle darkening where parted
    vec3 col = vertexColor.rgb * mix(vec3(0.76, 0.82, 0.84), vec3(1.14, 1.10, 0.96), along);
    col *= 1.0 - 0.32 * squash * (1.0 - along);

    vColor = col;
    vAlong = along;
    vStealth = vertexColor.a;
    gl_Position = mvp * vec4(p, 1.0);
}
"#;

pub const GRASS_FS: &str = r#"
in vec3 vColor;
in float vAlong;
in float vStealth;

out vec4 finalColor;

void main() {
    // Pure matte velvet grass — slight sun rim at tall stealth blade tips for crisp MOBA silhouette!
    vec3 col = vColor;
    if (vStealth > 0.5) {
        col += vec3(0.05, 0.08, 0.04) * smoothstep(0.65, 1.0, vAlong);
    }
    finalColor = vec4(col, 1.0);
}
"#;
