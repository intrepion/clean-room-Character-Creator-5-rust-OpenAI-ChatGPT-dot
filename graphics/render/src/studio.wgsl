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
    let key = normalize(vec3<f32>(-0.38,0.57,0.73));
    let rim = normalize(vec3<f32>(0.65,0.40,-0.59));
    let diffuse = 0.25 + 0.68*max(dot(n,key),0.)+0.12*max(dot(n,rim),0.);
    // The key-light half vector is in presentation space. Use roughness
    // to control both highlight width and strength, not emissive color.
    let gloss = 1.0-v.color.w;
    let h = normalize(key+vec3<f32>(0.,0.,1.));
    let spec = 0.20*gloss*gloss*pow(max(dot(n,h),0.),mix(8.,48.,gloss));
    let rgb = clamp(v.color.rgb*diffuse+vec3<f32>(spec),vec3<f32>(0.),vec3<f32>(1.));
    return vec4<f32>(rgb,1.);
}
