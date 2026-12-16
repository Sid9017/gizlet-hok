// Each panel transmits the blurred luminance of the live scene.
// A single soft coverage mask keeps all edges free of strokes or bevels.
uniform sampler2D texture0;
uniform vec4 panel;
void main() {
    vec2 p = fragTexCoord;
    vec2 d = vec2(0.90/80.,0.90/60.);
    vec3 scene = SAMPLE(texture0,p).rgb * .36;
    scene += .16 * (SAMPLE(texture0,p+vec2(d.x,0.)).rgb + SAMPLE(texture0,p-vec2(d.x,0.)).rgb
                  + SAMPLE(texture0,p+vec2(0.,d.y)).rgb + SAMPLE(texture0,p-vec2(0.,d.y)).rgb);
    float transmission = dot(scene,vec3(.2126,.7152,.0722));
    // Blend ivory with the blurred backdrop independently of edge coverage.
    const vec3 ivory = vec3(1., .949, .851);
    vec3 surface = mix(vec3(transmission), ivory, .60);
    vec2 halfSize = panel.zw*.5;
    float radius = min(16.,min(halfSize.x,halfSize.y));
    if (panel.z == panel.w) radius = halfSize.x;
    vec2 delta = abs(gl_FragCoord.xy-panel.xy)-halfSize+radius;
    float dist = length(max(delta,vec2(0.)))+min(max(delta.x,delta.y),0.)-radius;
    OUTPUT = vec4(surface,1.-smoothstep(-1.85,.10,dist));
}
