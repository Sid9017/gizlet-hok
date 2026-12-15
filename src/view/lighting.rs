use super::*;

// Use the same lighting equations for desktop GL, WebGL and the handheld's GLES.
const VERTEX: &str = r#"
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matNormal;
uniform mat4 matView;
out vec2 uv;
out vec4 paint;
out vec3 normal;
out vec3 surface;
out vec3 eye;
void main(){
    gl_Position = mvp * vec4(vertexPosition, 1.0);
    normal = mat3(matNormal) * vertexNormal;
    eye = vec3(matView[0][2], matView[1][2], matView[2][2]);
    uv = vertexTexCoord;
    surface = vertexPosition;
    paint = vertexColor;
}
"#;
const FRAGMENT: &str = r#"
in vec2 uv;
in vec4 paint;
in vec3 normal;
in vec3 surface;
in vec3 eye;
uniform vec4 colDiffuse;
uniform sampler2D texture0;
uniform float seconds;
out vec4 pixel;
void main(){
    vec4 base = texture(texture0, uv) * paint * colDiffuse;
    vec3 n = normalize(normal);
    vec3 key = normalize(vec3(-0.65, 1.0, 0.54));
    float sun = max(dot(n,key),0.0);
    float rim = 1.0 - max(0.0, dot(n,eye));
    vec3 color = base.rgb;
#ifdef LANDSCAPE
    vec2 p = surface.xz;
    float pool = smoothstep(0.45,0.99,-surface.y);
    float bank = smoothstep(7.0,10.0,abs(p.y));
    float shade = 0.5 + 0.25*sin(p.x*1.13+p.y*0.54) + 0.25*cos(p.x*0.85-p.y*1.54);
    float dapple = sin(4.8*p.x+3.7*p.y)*sin(5.2*p.y+sin(4.0*p.x));
    float shadow = smoothstep(0.24,0.86,shade+dapple*0.13);
    color *= mix(vec3(0.80,0.90,1.02),vec3(1.12,1.06,0.94),shadow);
    color *= mix(1.0,0.71+0.45*sun+0.16*dapple,bank);
    if (pool > 0.0) {
        float ripples = cos(p.y*16.0+seconds*2.6+sin(p.x*3.1+seconds));
        float caustic = sin(p.y*7.1+seconds*1.7+1.8*sin(p.x*2.3+seconds*0.9));
        color += vec3(0.15,0.37,0.31) * pool * smoothstep(1.14,1.98,ripples+caustic);
    }
#else
    vec3 halfway = normalize(key + eye);
    float highlight = pow(max(0.0,dot(n, halfway)),22.0);
    color *= vec3(0.72,0.77,0.88) + sun*vec3(0.49,0.43,0.38);
    color += vec3(0.16,0.24,0.31)*rim*rim*rim + vec3(0.18,0.15,0.11)*highlight;
    color += 0.10*max(0.0, dot(n, vec3(0.6,0.5,-0.55))) * vec3(0.6,0.86,1.0);
#endif
    pixel = vec4(color,base.a);
}
"#;

pub(super) struct Lighting {
    characters: r::Shader,
    terrain: r::Shader,
    seconds: i32,
}
fn compile(landscape: bool) -> r::Shader {
    let es = unsafe { r::rlGetVersion() } == r::rlGlVersion::RL_OPENGL_ES_20 as i32;
    let version = if es {
        "#version 100\nprecision highp float;\n"
    } else if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        "#version 300 es\nprecision highp float;\n"
    } else {
        "#version 330\n"
    };
    let flags = if landscape { "#define LANDSCAPE\n" } else { "" };
    let mut vertex = VERTEX.to_string();
    let mut frag = FRAGMENT.to_string();
    if es {
        vertex = vertex
            .replace("\nin ", "\nattribute ")
            .replace("\nout ", "\nvarying ");
        frag = frag
            .replace("out vec4 pixel;", "")
            .replace("\nin ", "\nvarying ")
            .replace("pixel =", "gl_FragColor =")
            .replace("texture(", "texture2D(");
    }
    let vs = CString::new(format!("{version}{vertex}")).unwrap();
    let fs = CString::new(format!("{version}{flags}{frag}")).unwrap();
    unsafe { r::LoadShaderFromMemory(vs.as_ptr(), fs.as_ptr()) }
}
impl Lighting {
    pub(super) fn new() -> Self {
        let terrain = compile(true);
        let seconds = unsafe { r::GetShaderLocation(terrain, c"seconds".as_ptr()) };
        Self {
            terrain,
            characters: compile(false),
            seconds,
        }
    }
    pub(super) fn apply(&self, model: Model, landscape: bool) {
        let shader = if landscape {
            self.terrain
        } else {
            self.characters
        };
        unsafe {
            for i in 0..model.materialCount as usize {
                (*model.materials.add(i)).shader = shader;
            }
        }
    }
    pub(super) fn update_water(&self, t: f32) {
        if self.seconds >= 0 {
            unsafe {
                r::SetShaderValue(
                    self.terrain,
                    self.seconds,
                    (&t as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
            }
        }
    }
}
impl Drop for Lighting {
    fn drop(&mut self) {
        unsafe {
            for shader in [self.terrain, self.characters] {
                if shader.id != r::rlGetShaderIdDefault() {
                    r::UnloadShader(shader);
                }
            }
        }
    }
}
