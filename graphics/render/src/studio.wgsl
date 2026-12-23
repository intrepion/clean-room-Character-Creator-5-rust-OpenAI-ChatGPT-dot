// Original minimal studio lighting. Camera rotates in presentation space;
// no model mutation or per-frame vertex uploads are needed for orbit/zoom.
struct Camera { rotation: vec4<f32>, view: vec4<f32>, center: vec4<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};
struct VertexOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
};
fn rotate(p: vec3<f32>) -> vec3<f32> {
    let s = camera.rotation.x;
    let c = camera.rotation.y;
    let sp = camera.rotation.z;
    let cp = camera.rotation.w;
    let q = vec3<f32>(c*p.x+s*p.z, p.y, -s*p.x+c*p.z);
    return vec3<f32>(q.x, cp*q.y-sp*q.z, sp*q.y+cp*q.z);
}
@vertex fn vs_main(v: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let p = rotate(v.position - vec3<f32>(camera.center.x, camera.view.y, camera.center.y));
    let depth = camera.view.x - p.z;
    let near = 0.05;
    let far = 20.0;
    // Use a constant homogeneous scale for parallel projection. The
    // orthographic zoom changes the framing scale, not the clip planes.
    if camera.center.z > 0.5 {
        let w = camera.view.x;
        let ortho_depth = 5.0 - p.z;
        out.clip = vec4<f32>(p.x*camera.view.w/camera.view.z, p.y*camera.view.w, w*(ortho_depth-near)/(far-near), w);
    } else {
        out.clip = vec4<f32>(p.x*camera.view.w/camera.view.z, p.y*camera.view.w, far/(far-near)*depth-near*far/(far-near), depth);
    }
    out.normal = rotate(v.normal);
    out.color = v.color;
    return out;
}
@fragment fn fs_main(v: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(v.normal);
    var key = normalize(vec3<f32>(-0.38,0.57,0.73));
    let rim = normalize(vec3<f32>(0.65,0.40,-0.59));
    var ambient = 0.25;
    var keyStrength = 0.68;
    var rimStrength = 0.12;
    var specStrength = 0.20;
    // The last existing camera uniform lane is session-only presentation.
    if camera.center.w > 1.5 {
        key = normalize(vec3<f32>(0.83,0.38,0.40));
        ambient = 0.18; keyStrength = 0.75; rimStrength = 0.15; specStrength = 0.16;
    } else if camera.center.w > 0.5 {
        key = normalize(vec3<f32>(0.,0.25,1.));
        ambient = 0.50; keyStrength = 0.43; rimStrength = 0.07; specStrength = 0.06;
    }
    let diffuse = ambient + keyStrength*max(dot(n,key),0.)+rimStrength*max(dot(n,rim),0.);
    // The key-light half vector is in presentation space. Use roughness
    // to control both highlight width and strength, not emissive color.
    let gloss = 1.0-v.color.w;
    let h = normalize(key+vec3<f32>(0.,0.,1.));
    let spec = specStrength*gloss*gloss*pow(max(dot(n,h),0.),mix(8.,48.,gloss));
    let rgb = clamp(v.color.rgb*diffuse+vec3<f32>(spec),vec3<f32>(0.),vec3<f32>(1.));
    return vec4<f32>(rgb,1.);
}
