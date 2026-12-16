// Modulate the earth and rock meshes with broad patches of moving shade.
// Coordinates are in world space and stay put while the camera moves.
uniform float elapsed;
void main(){
    vec2 p=fragTexCoord*100.;
    float x=p.x;
    float y=p.y;
    float patch=sin(x*.065+sin(y*.047)*1.85)+cos(y*.067-x*.048);
    float shade=sin(x*.035+elapsed*.29+sin(y*.047))+.72*cos(y*.039-x*.011)+patch*.34;
    float canopy=1.-smoothstep(-.93,-.35,shade);
    float fine=sin(x*.147+sin(y*.25)*.8+elapsed*.3)*sin(y*.173+x*.091);
    vec3 earth=fragColor.rgb*vec3(.96,.96,.95);
    earth*=1.+.049*patch+.029*fine;
    earth=mix(earth,earth*vec3(.67,.78,.88),canopy*.87);
    OUTPUT=vec4(earth,1.);
}
