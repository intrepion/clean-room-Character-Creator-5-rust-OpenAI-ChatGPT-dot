#include <metal_stdlib>
using namespace metal;

// Same original studio camera and linear lighting as raw wgpu.
// The drawable is sRGB; hardware performs the linear-to-sRGB conversion.
struct Camera { float4 rotation; float4 view; float4 center; };
struct Vertex {
    float3 position [[attribute(0)]];
    float3 normal [[attribute(1)]];
    float4 color [[attribute(2)]];
};
struct Varying {
    float4 clip [[position]];
    float3 normal;
    float4 color;
    float lighting;
};
float3 rotateStudio(float3 p, constant Camera& camera) {
    float4 r=camera.rotation;
    float3 q=float3(r.y*p.x+r.x*p.z,p.y,-r.x*p.x+r.y*p.z);
    return float3(q.x,r.w*q.y-r.z*q.z,r.z*q.y+r.w*q.z);
}
vertex Varying studioVertex(Vertex v [[stage_in]],constant Camera& camera [[buffer(1)]]) {
    float3 p=rotateStudio(v.position-float3(camera.center.x,camera.view.y,camera.center.y),camera);
    float depth=camera.view.x-p.z;
    const float near=0.05,far=20.;
    Varying out;
    if(camera.center.z>0.5f) {
        float w=camera.view.x;
        float orthoDepth=5.0f-p.z;
        out.clip=float4(p.x*camera.view.w/camera.view.z,p.y*camera.view.w,
            w*(orthoDepth-near)/(far-near),w);
    } else {
        out.clip=float4(p.x*camera.view.w/camera.view.z,p.y*camera.view.w,
            far/(far-near)*depth-near*far/(far-near),depth);
    }
    out.normal=rotateStudio(v.normal,camera);
    out.color=v.color;
    out.lighting=camera.center.w;
    return out;
}
fragment float4 studioFragment(Varying v [[stage_in]]) {
    float3 n=normalize(v.normal);
    float3 key=normalize(float3(-0.38,0.57,0.73));
    float3 rim=normalize(float3(0.65,0.40,-0.59));
    float ambient=0.25,keyStrength=0.68,rimStrength=0.12,specStrength=0.20;
    if(v.lighting>1.5f) {
        key=normalize(float3(0.83,0.38,0.40));
        ambient=0.18;keyStrength=0.75;rimStrength=0.15;specStrength=0.16;
    } else if(v.lighting>0.5f) {
        key=normalize(float3(0.,0.25,1.));
        ambient=0.50;keyStrength=0.43;rimStrength=0.07;specStrength=0.06;
    }
    float diffuse=ambient+keyStrength*max(dot(n,key),0.)+rimStrength*max(dot(n,rim),0.);
    float gloss=1.0f-v.color.w;
    float3 h=normalize(key+float3(0.0f,0.0f,1.0f));
    float spec=specStrength*gloss*gloss*pow(max(dot(n,h),0.0f),mix(8.0f,48.0f,gloss));
    return float4(clamp(v.color.rgb*diffuse+float3(spec),float3(0.),float3(1.)),1.);
}
