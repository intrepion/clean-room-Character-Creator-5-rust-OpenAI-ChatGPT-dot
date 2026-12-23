#version 300 es
precision highp float;
in vec3 vNormal;
in vec4 vColor;
uniform vec4 center;
out vec4 fragment;
vec3 linearToSrgb(vec3 rgb) {
    return mix(1.055*pow(rgb,vec3(1.0/2.4))-0.055,12.92*rgb,lessThanEqual(rgb,vec3(0.0031308)));
}
void main() {
    vec3 n=normalize(vNormal);
    vec3 key=normalize(vec3(-0.38,0.57,0.73));
    vec3 rim=normalize(vec3(0.65,0.40,-0.59));
    float ambient=0.25,keyStrength=0.68,rimStrength=0.12,specStrength=0.20;
    if(center.w>1.5) {
        key=normalize(vec3(0.83,0.38,0.40));
        ambient=0.18;keyStrength=0.75;rimStrength=0.15;specStrength=0.16;
    } else if(center.w>0.5) {
        key=normalize(vec3(0.0,0.25,1.0));
        ambient=0.50;keyStrength=0.43;rimStrength=0.07;specStrength=0.06;
    }
    float diffuse=ambient+keyStrength*max(dot(n,key),0.0)+rimStrength*max(dot(n,rim),0.0);
    float gloss=1.0-vColor.w;
    vec3 h=normalize(key+vec3(0.0,0.0,1.0));
    float spec=specStrength*gloss*gloss*pow(max(dot(n,h),0.0),mix(8.0,48.0,gloss));
    fragment=vec4(linearToSrgb(clamp(vColor.rgb*diffuse+vec3(spec),0.0,1.0)),1.0);
}
