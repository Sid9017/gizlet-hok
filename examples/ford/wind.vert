// The glTF V coordinate is flipped on export. Every blade in a small
// patch shares a root, but the tip responds more strongly than the knee.
in vec3 vertexPosition;
in vec4 vertexColor;
in vec2 vertexTexCoord;
uniform mat4 mvp;
uniform sampler2D texture0;
uniform float elapsed;
out vec4 fragColor;
out vec2 fragTexCoord;

void main() {
    float slot = floor(1.0 - vertexTexCoord.y);
    vec2 cell = vec2(mod(slot,128.), floor(slot/128.));
    vec4 motion = SAMPLE(texture0,(cell+.5)/128.);
    float flex = vertexTexCoord.x;
    vec3 p = vertexPosition;
    float gust = sin(dot(p.xz,vec2(.026,.034)) + elapsed*2.1
                   + .85*sin(p.z*.089-elapsed));
    float flicker = sin(p.x*.16+p.z*.11 + elapsed*4.6);
    p.xz += flex * ((motion.xy*255. - 128.) * .25);
    if (motion.a < .5) {
        p.x += flex * (-1.1 + gust*1.37 + .60*flicker);
        float ground = motion.a*127.5;
        p.y = mix(p.y, ground, .83*motion.z);
        p.y -= flex * (.56 + .43*gust);
    }
    fragColor = vec4(vertexColor.rgb * (1. + flex*(.074*gust+.033*flicker)),1.);
    fragTexCoord = vec2(p.x*.01, 1.+p.z*.01);
    gl_Position = mvp*vec4(p,1.);
}
