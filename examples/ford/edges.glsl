// A five-tap, contrast-gated edge resolve. Diagonal bilinear samples
// cover nine texels. Text and gauges are composited after this pass.
uniform sampler2D texture0;
void main() {
    vec2 p = fragTexCoord;
    vec2 d = vec2(.61/640.,.61/480.);
    vec3 focus = SAMPLE(texture0,p).rgb;
    vec3 a = SAMPLE(texture0,p+d).rgb;
    vec3 b = SAMPLE(texture0,p-d).rgb;
    vec3 c = SAMPLE(texture0,p+vec2(d.x,-d.y)).rgb;
    vec3 e = SAMPLE(texture0,p-vec2(d.x,-d.y)).rgb;
    vec3 luma = vec3(.24,.61,.15);
    float ab = abs(dot(a-b,luma));
    float ce = abs(dot(c-e,luma));
    vec3 filtered = mix(.5*(a+b),.5*(c+e),clamp(.5+.84*(ab-ce),.24,.76));
    float contrast = max(max(ab,ce),abs(dot(focus-filtered,luma)));
    OUTPUT = vec4(mix(focus,filtered,.64*smoothstep(.037,.26,contrast)),1.);
}
