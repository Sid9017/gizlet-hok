//! Pure-Matte Storybook Gouache GLSL shaders (Desktop GL 3.3 + GLES 3.0 / WebGL 2).
//!
//! Directly follows `Sid9017/element`'s `style_bible.json`, `gouache.rs`, `grove.frag`, and `meadow.glsl`:
//! - Real `2048x2048` texel-snapped directional 9-tap PCF soft shadow map (`uShadow`)
//! - Shared painted `uCarpet` + `uPlots` grass-blade brushstrokes under the 3D instanced velvet lawn
//! - Ragged organic earth/stone lane borders (zero flat blurry green or hard seams!)
//! - ZERO specular reflection on matte terrain, stone, wood, brick, and oxidized cast-iron
//! - Subtle optional wide-angle optical barrel curvature + `element` `vivid()` gouache color pass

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
// 0. SHARED MEADOW CONSTANTS & COLOR HARMONY (Terrain + Carpet + 3D Blades)
// ============================================================================

pub const MEADOW_SHARED_GLSL: &str = r#"
const vec2 CAMERA_SIDE = vec2(0.0, 1.0); // level direction from Hero toward MOBA camera (+Z)
const float CARPET = 8.0;                // metres one repeat of the painted blade carpet covers
const float CARPET_HEIGHT = 0.60;        // metres its brightest height stands for
const float CARPET_HIDES = 0.78;         // cot(52 deg) ground occlusion per metre of blade height
const float PLOTS = 48.0;                // metres one repeat of the organic patch map covers

// Base velvet grass tone before clump/light patches:
// Blue SW = lush `element` emerald meadow; Red NE = warm alpine-forge autumn olive;
// Stealth bushes = richer deeper shade so all 22 tactical zones read cleanly without looking plastic.
vec3 meadowTone(float industry, float isBush) {
    vec3 blueGrass = mix(vec3(0.295, 0.495, 0.190), vec3(0.195, 0.440, 0.210), isBush);
    vec3 redGrass  = mix(vec3(0.515, 0.435, 0.215), vec3(0.455, 0.315, 0.155), isBush);
    return mix(blueGrass, redGrass, industry);
}

// Exact `element` patch shift: deep cool blue-green clumps (0) -> warm sunlit chartreuse patches (1)
vec3 meadowPatch(vec3 grass, float tone) {
    return grass * mix(vec3(0.70, 0.84, 0.98), vec3(1.42, 1.26, 1.08), tone);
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
// 2. TERRAIN SHADER (Painted `uCarpet` + `uPlots` + Ragged Lanes + PCF Shadows)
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

void main() {
    vec3 N = normalize(vWorldNorm);
    vec2 p = vWorldPos.xz;
    float industry = vMask.r;
    float roadRaw = vMask.g;
    float bushSoil = vMask.b;
    float bakedAo = mix(0.68, 1.0, vMask.a);

    // 1. Painted grass-blade carpet matching our exact 3D instanced blades (`element/grove.frag`!)
    vec2 blade = texture(uCarpet, p / CARPET).rg;
    vec4 plot = texture(uPlots, (p + CAMERA_SIDE * (blade.x * CARPET_HEIGHT * CARPET_HIDES)) / PLOTS);
    vec3 grassPig = meadowPatch(meadowTone(industry, bushSoil), plot.r)
                  * mix(0.86, 1.06, blade.x) * (0.95 + 0.09 * blade.y);

    // Subtle humus shadowing inside all 22 MOBA stealth bush footprints so they stay crisp from Overview too
    grassPig *= mix(1.0, 0.80, bushSoil * 0.65);

    // 2. Ragged organic MOBA lanes (`element/grove.frag` worn earth + weathered flagstone/terracotta!)
    float worn = roadRaw + (texture(uPlots, p / PLOTS).b - 0.5) * 0.46 + (vnoise(p * 4.8 + 7.1) - 0.5) * 0.18;
    float roadMask = smoothstep(0.38, 0.52, worn) * step(0.01, roadRaw) * smoothstep(0.55, 0.76, N.y);

    float grain = vnoise(p * 2.1) * 0.5 + vnoise(p * 5.8) * 0.3 + vnoise(p * 15.0) * 0.2;
    float brush = dot(sampleDual(texture0, p * 0.13), vec3(0.333));
    vec3 tStone = sampleDual(uTexStone, p * 0.11);
    vec3 tGold  = sampleDual(uTexGold, p * 0.09);

    // Blue lanes: warm packed storybook earth with subtle weathered stone brushwork (matching `element`!)
    vec3 blueEarth = mix(vec3(0.65, 0.52, 0.36), vec3(0.81, 0.68, 0.49), smoothstep(0.22, 0.76, grain)) * (0.80 + 0.42 * brush);
    vec3 blueRoad  = mix(blueEarth, tStone * vec3(0.86, 0.80, 0.68), 0.16);
    // Darker damp rim right where ragged grass meets earth (signature `element` depth!)
    blueRoad *= mix(vec3(0.64, 0.58, 0.50), vec3(1.0), smoothstep(0.44, 0.82, worn));

    // Red lanes: warm scorched clay-terracotta + subtle iron-cobble brushwork
    vec3 redEarth = mix(vec3(0.55, 0.34, 0.24), vec3(0.71, 0.45, 0.30), smoothstep(0.22, 0.76, grain)) * (0.78 + 0.44 * dot(tGold, vec3(0.333)));
    vec3 redRoad  = mix(redEarth, tStone * vec3(0.74, 0.46, 0.36), 0.16);
    redRoad *= mix(vec3(0.56, 0.46, 0.42), vec3(1.0), smoothstep(0.44, 0.82, worn));

    vec3 roadCol = mix(blueRoad, redRoad, industry);
    vec3 albedo = mix(grassPig, roadCol, roadMask * 0.96);

    // 3. Crisp triplanar cliff strata on steep slopes & outer canyon rims
    vec3 tCliff = sampleTriplanar(uTexCliff, vWorldPos, N, 0.11);
    float strataN = vnoise(p * 0.35 + vec2(vWorldPos.y * 0.25, -vWorldPos.y * 0.18));
    float cliffMask = smoothstep(0.84, 0.66, N.y + (strataN - 0.5) * 0.08) * (1.0 - roadMask * 0.65);
    vec3 cliffTint = mix(vec3(0.72, 0.76, 0.72), vec3(0.64, 0.45, 0.38), industry);
    albedo = mix(albedo, tCliff * cliffTint * 1.12, cliffMask);

    // 4. Wet shoreline darkening near central jade river (WATER_SURFACE_Y = -0.18)
    float wet = 1.0 - smoothstep(-0.32, 0.26, vWorldPos.y);
    vec3 wetSand = mix(vec3(0.28, 0.46, 0.44), vec3(0.36, 0.34, 0.31), industry);
    albedo = mix(albedo, wetSand, wet * 0.68);

    // 5. Real 2048x2048 directional PCF soft shadow + pure-matte storybook gouache lighting (ZERO specular!)
    float sunVis = sampleShadow(N);
    float ndl = dot(N, SUN_DIR);
    float lit = smoothstep(-0.14, 0.30, ndl) * sunVis;
    float topSun = smoothstep(0.48, 0.84, ndl) * sunVis;
    vec3 light = mix(vec3(0.50, 0.63, 0.71), vec3(1.02, 0.99, 0.91), lit);
    light = mix(light, vec3(1.08, 1.06, 0.98), topSun * 0.18);

    vec3 color = albedo * light * bakedAo;

    // Wide horizon mist
    float dist = length(p - uFocus.xz);
    float haze = smoothstep(74.0, 185.0, dist) * 0.38;
    vec3 mistCol = mix(vec3(0.69, 0.85, 0.84), vec3(0.84, 0.76, 0.70), industry * 0.55);
    color = mix(color, mistCol, haze);

    finalColor = vec4(color, 1.0);
}
"#;

// ============================================================================
// 3. PURE-MATTE PROP & ARCHITECTURAL SHADER (Cycles AO + 9-Tap PCF Shadow)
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

uniform sampler2D texture0; // Per-prop Cycles Gouache Bake (RGB=albedo, A=AO)
uniform sampler2D uShadow;  // 2048x2048 directional PCF shadow map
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
            ao = mix(0.66, 1.0, gTex.a) * mix(0.84, 1.0, smoothstep(0.0, 0.22, vLocalPos.y));
        } else if (matClass == 1) {
            ao = mix(0.64, 1.0, gTex.a);
        } else if (matClass == 2) {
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
        float fres = pow(1.0 - max(dot(N, vec3(0.0, 0.7, 0.7)), 0.0), 2.0);
        color = albedo * (1.22 + 0.35 * fres);
    } else {
        float shadow = sampleShadow(N);
        float ndl = dot(N, SUN_DIR);
        float lit = (matClass == 2)
            ? smoothstep(-0.26, 0.36, ndl) * mix(0.55, 1.0, shadow)
            : smoothstep(-0.14, 0.30, ndl) * shadow;
        float topSun = smoothstep(0.48, 0.84, ndl) * shadow;
        vec3 light = mix(vec3(0.44, 0.58, 0.72), vec3(1.02, 0.99, 0.91), lit);
        light = mix(light, vec3(1.12, 1.08, 0.95), topSun * 0.26);
        color = albedo * light * ao;
    }

    float dist = length(vWorldPos.xz - uParams.zw);
    float haze = smoothstep(74.0, 185.0, dist) * 0.36;
    color = mix(color, vec3(0.72, 0.85, 0.85), haze);

    finalColor = vec4(color, uTint.a * vVertCol.a);
}
"#;

// ============================================================================
// 4. CENTRAL JADE RIVER & WATERFALL SHADER (Caustics + Foam + Swaying Shadows)
// ============================================================================

pub const WATER_VS: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor; // r=depth (0..1), g=is_waterfall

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
    if (vertexColor.g < 0.5) {
        p.y += sin(p.x * 0.45 + p.z * 0.35 - uTime * 1.9) * 0.025 * vertexColor.r;
    }
    vec4 wp = matModel * vec4(p, 1.0);
    vWorldPos = wp.xyz;
    vUv = vertexTexCoord;
    vInfo = vertexColor;
    vLightSpace = lightVP * wp;
    gl_Position = mvp * vec4(p, 1.0);
}
"#;

pub const WATER_FS: &str = r#"
in vec3 vWorldPos;
in vec2 vUv;
in vec4 vInfo; // r=depth, g=is_waterfall
in vec4 vLightSpace;

uniform sampler2D uShadow;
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

    vec2 flowUv = vWorldPos.xz * 0.30 + vec2(-uTime * 0.14, -uTime * 0.14);
    float n1 = vnoise(flowUv * 1.8);
    float n2 = vnoise(flowUv * 3.3 + vec2(uTime * 0.18, -uTime * 0.12));
    float sunVis = waterShadow(vec2(n1 - 0.5, n2 - 0.5) * 0.0024);

    vec3 shallowCol = vec3(0.32, 0.85, 0.88);
    vec3 deepCol    = vec3(0.08, 0.52, 0.74);
    vec3 col = mix(shallowCol, deepCol, smoothstep(0.08, 0.85, depth));

    float caustic = smoothstep(0.60, 0.84, n1 * 0.55 + n2 * 0.45);
    col += vec3(0.20, 0.38, 0.38) * caustic * mix(0.30, 0.95, sunVis) * mix(0.75, 0.25, depth);
    col *= mix(0.76, 1.0, sunVis);

    float edge = depth + (n1 - 0.5) * 0.09;
    float shoreFoam = 1.0 - smoothstep(0.02, 0.13, edge);
    float innerRipple = (1.0 - smoothstep(0.015, 0.055, abs(edge - 0.22))) * 0.45 * smoothstep(0.45, 0.75, n2);
    float foam = clamp(shoreFoam * 0.92 + innerRipple, 0.0, 1.0);
    col = mix(col, vec3(0.96, 0.99, 1.00), foam);

    float dist = length(vWorldPos.xz - uFocus.xz);
    float haze = smoothstep(76.0, 185.0, dist) * 0.34;
    col = mix(col, vec3(0.70, 0.86, 0.86), haze);

    finalColor = vec4(col, mix(0.78, 0.94, smoothstep(0.0, 0.45, depth)));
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

// Exact `element/gouache.rs` `vivid()` gouache midtone lift + colour purity curve
vec3 vivid(vec3 c) {
    c *= 1.39 - 0.40 * c;
    return mix(vec3(dot(c, vec3(0.30, 0.59, 0.11))), c, 1.15);
}

void main() {
    vec2 uv = vUv;
    float k = uLens.x;
    if (k > 0.0001) {
        vec2 p = vUv * 2.0 - 1.0;
        vec2 pa = vec2(p.x * uLens.z, p.y);
        float r2 = dot(pa, pa);
        // Subtle convex wide-angle barrel curve (zoom-fitted by uLens.y so zero black edges ever appear!)
        uv = (p * (1.0 + k * r2) * uLens.y) * 0.5 + 0.5;
    }
    vec3 col = texture(uSceneColor, clamp(uv, vec2(0.001), vec2(0.999))).rgb;

    // Gentle storybook vignette matching `element`
    vec2 centered = (vUv - 0.5) * vec2(1.0, 0.85);
    col *= 1.0 - 0.07 * smoothstep(0.50, 0.98, length(centered));

    finalColor = vec4(vivid(col), 1.0);
}
"#;
