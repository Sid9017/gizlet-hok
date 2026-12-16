// Low-resolution blur pyramid. Each tap blends four source texels.
// Use framebuffer UVs throughout so the second pass preserves orientation.
uniform sampler2D texture0;
uniform vec2 stepUV;
void main() {
    vec2 p = fragTexCoord;
    vec2 a = stepUV;
    vec2 b = vec2(a.x, -a.y);
    vec3 softened = (SAMPLE(texture0,p+a).rgb + SAMPLE(texture0,p-a).rgb
                   + SAMPLE(texture0,p+b).rgb + SAMPLE(texture0,p-b).rgb) * .25;
    OUTPUT = vec4(softened,1.);
}
