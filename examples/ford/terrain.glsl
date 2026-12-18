// Grass tips and the painted ground receive the same moving canopy.
uniform float elapsed;
float seed(vec2 p) {
    vec2 a = fract(p * vec2(.1631,.1327));
    a += dot(a, a.yx + 19.19);
    return fract((a.x+a.y)*a.y);
}
float field(vec2 p) {
    vec2 c=floor(p), u=fract(p);
    u=u*u*(3.-2.*u);
    return mix(mix(seed(c),seed(c+vec2(1,0)),u.x),
               mix(seed(c+vec2(0,1)),seed(c+1.),u.x),u.y);
}
void main(){
    vec2 p = (fragTexCoord-vec2(0.,1.))*100.;
    vec2 q = p+vec2(2.7*sin(p.y*.03+elapsed),2.1*cos(p.x*.04-elapsed*.8));
    float drift = field(q*.008 + elapsed*vec2(.018,.009));
    float leaves = field(.047*q) + .36*field(.118*q);
    float islands = .84*drift + .26*leaves;
    float penumbra = smoothstep(.565,.735,islands);
    float shadow = .41*penumbra + .34*smoothstep(.70,.746,islands);
    vec3 light = fragColor.rgb;
    float grain = field(p*vec2(.224,.367)+leaves);
    light *= .957+.076*grain+.077*smoothstep(.78,1.13,leaves);
    vec3 cool = light*vec3(.49,.66,.79)+vec3(.014,.033,.083);
    OUTPUT = vec4(mix(light,cool,shadow),1.);
}
