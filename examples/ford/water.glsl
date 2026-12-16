uniform float elapsed;
void main(){
    float s=fragTexCoord.x*1344.-672.;
    float t=fragTexCoord.y;
    float w=t*2.-1.;
    float phase=s*.051-elapsed*1.52;
    float wave=sin(phase+w*7.)+sin(w*29.+phase*.51+sin(phase*.76));
    float light=sin(w*38.+wave*1.79+sin(phase*.85))-cos(phase*1.72-w*3.);
    float shore=smoothstep(.93,.99,abs(w)+.018*wave);
    float foam=smoothstep(1.77,1.96,light);
    vec3 tint=fragColor.rgb+vec3(.03,.066,.074)*wave*.54;
    tint+=vec3(.29,.26,.19)*(foam+shore);
    OUTPUT=vec4(tint,1.);
}
