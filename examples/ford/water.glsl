uniform sampler2D texture0;
uniform float elapsed;

void main() {
    vec2 ground = fragTexCoord - vec2(0.5,0.464);
    float shore = abs(dot(ground,vec2(0.66,-0.75)));
    float water = 1.0 - smoothstep(0.060,0.117,shore);
    vec2 uv = fragTexCoord;
    float shimmer = 0.0;
    if (water > 0.0) {
        float wave = sin(ground.y*211.0+sin(ground.x*63.0-elapsed*1.7)+elapsed*2.6);
        float drift = sin(ground.y*99.0+ground.x*17.0+sin(ground.x*45.0+elapsed));
        uv.y += wave*drift*0.0016*water;
        shimmer = smoothstep(0.82,1.0,wave*drift)*water;
    }
    vec3 base = SAMPLE(texture0,uv).rgb;

    float light = dot(base, vec3(0.23, 0.65, 0.12));
    base = mix(vec3(light), base, 1.36);
    base = pow(max(vec3(0.0),base),vec3(0.85))*1.21;
    base *= mix(vec3(1.04,1.03,1.06),vec3(0.86,1.16,1.24),water);
    base += vec3(0.008,0.022,0.044) + vec3(0.09,0.17,0.21)*shimmer;
    base += vec3(0.00,0.125,0.113)*exp(-abs(shore-0.093)*85.0);
    base += vec3(0.23,0.13,0.02) * smoothstep(0.07,0.28,base.r-base.g);
    base *= fragColor.rgb;
    base += vec3(0.66,0.34,0.018) * max(0.0,fragColor.r-fragColor.b);
    OUTPUT = vec4(base,1.0);
}
