#version 300 es
precision highp float;
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec3 color;
uniform vec4 rotation;
uniform vec4 view;
uniform vec4 center;
out vec3 vNormal;
out vec3 vColor;
vec3 rotate(vec3 p) {
    vec3 q=vec3(rotation.y*p.x+rotation.x*p.z,p.y,-rotation.x*p.x+rotation.y*p.z);
    return vec3(q.x,rotation.w*q.y-rotation.z*q.z,rotation.z*q.y+rotation.w*q.z);
}
void main() {
    vec3 p=rotate(position-vec3(center.x,view.y,center.y));
    float depth=view.x-p.z;
    const float near=0.05;
    const float far=20.0;
    // GL clip depth is [-w,+w], unlike the shared wgpu [0,+w].
    float z=2.0*(far/(far-near)*depth-near*far/(far-near))-depth;
    if(center.z>0.5) {
        float w=view.x;
        float orthoDepth=5.0-p.z;
        gl_Position=vec4(p.x*view.w/view.z,p.y*view.w,w*(2.0*(orthoDepth-near)/(far-near)-1.0),w);
    } else {
        gl_Position=vec4(p.x*view.w/view.z,p.y*view.w,z,depth);
    }
    vNormal=rotate(normal);
    vColor=color;
}
