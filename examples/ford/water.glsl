// Local channel coordinates keep flow, reflected light and foam anchored
// to both meanders while the overhead camera follows the player.
uniform float elapsed;
float randomCell(vec2 p) {
    vec3 a=fract(p.xyx*vec3(.1341,.1587,.1621));
    a+=dot(a,a.zxy+17.71);
    return fract((a.x+a.z)*a.y);
}
float swell(vec2 p) {
    vec2 u=fract(p), cell=floor(p);
    u=u*u*(3.-2.*u);
    return mix(mix(randomCell(cell),randomCell(cell+vec2(1.,0.)),u.x),
               mix(randomCell(cell+vec2(0.,1.)),randomCell(cell+1.),u.x),u.y);
}
void main() {
    float s=fragTexCoord.x*4544.-2272.;
    float v=2.*fragTexCoord.y-1.;
    float w=v*(67.+7.*sin(s*.023)+3.*cos(s*.047));
    float time=elapsed;
    float slow=swell(vec2(.023*s-.37*time,w*.061+sin(s*.026)*.44));
    float ripple=swell(vec2(.044*s-.68*time,.138*w+slow*1.6));
    float edge=(1.-abs(v))*67.+(slow-.53)*3.45+ripple*1.4;
    vec3 tint=mix(vec3(.36,.845,.763),vec3(.053,.555,.682),smoothstep(.6,42.,edge));
    tint=mix(tint,fragColor.rgb,.32);
    tint+=vec3(.067,.106,.097)*smoothstep(.38,.57,slow+ripple*.23);
    tint+=vec3(.085,.073,.036)*smoothstep(.66,.71,slow+ripple*.16);
    float edgeLine=1.-smoothstep(.08,1.25,abs(edge-2.2));
    float lace=(1.-smoothstep(.1,.87,abs(edge-5.4)))*smoothstep(.27,.71,ripple);
    vec2 plane=vec2(.76*s+.65*w,.65*s-.76*w);
    float twinkle=swell(vec2(plane.x*.062-time*.87,plane.y*.46-time*.33+1.53*slow+.41*ripple));
    float runs=swell(vec2(.081*s-time*.88,w*.30+slow));
    tint+=vec3(.07,.081,.08)*smoothstep(.64,.91,runs);
    float streak=smoothstep(.759,.913,twinkle)*smoothstep(.42,.68,ripple);
    float sparkle=smoothstep(.87,.965,twinkle);
    float foam=clamp(.79*edgeLine+.68*lace+.69*streak+.46*sparkle,0.,1.);
    OUTPUT=vec4(mix(tint,vec3(.92,1.,.965),foam),1.);
}
