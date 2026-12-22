//! Original, morphable adult bust control surface and GLB export. This is
//! deliberately a geometry pilot, not the finished character or renderer.
use formwright_engine::{Appearance, Character, Morph};
use std::f32::consts::{PI, TAU};

const SIDES: usize = 96;
const SUBDIVISIONS: usize = 4;
// Independently authored horizontal anatomical cross-sections, in metres.
// (height, transverse radius, sagittal radius, sagittal centre).
// +Y up; +Z forward. Shoulders/neck, mandible, midface, forehead, crown.
const SECTIONS: [[f32; 4]; 19] = [
    [1.340, 0.185, 0.083, -0.014],
    [1.365, 0.192, 0.086, -0.012],
    [1.398, 0.173, 0.074, -0.014],
    [1.427, 0.105, 0.059, -0.013],
    [1.455, 0.054, 0.046, -0.011],
    [1.488, 0.045, 0.044, -0.009],
    [1.526, 0.047, 0.046, -0.007],
    [1.548, 0.049, 0.052, 0.005],
    [1.566, 0.060, 0.065, 0.014],
    [1.584, 0.069, 0.075, 0.013],
    [1.604, 0.073, 0.085, 0.007],
    [1.625, 0.077, 0.091, 0.003],
    [1.648, 0.076, 0.096, -0.001],
    [1.670, 0.075, 0.096, -0.002],
    [1.693, 0.077, 0.092, -0.004],
    [1.720, 0.078, 0.087, -0.007],
    [1.746, 0.071, 0.079, -0.010],
    [1.769, 0.052, 0.058, -0.013],
    [1.786, 0.018, 0.023, -0.014],
];
const RINGS: usize = (SECTIONS.len() - 1) * SUBDIVISIONS + 1;

#[derive(Clone, Debug)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

fn cubic(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    0.5 * ((2.0 * b)
        + (-a + c) * t
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
        + (-a + 3.0 * b - 3.0 * c + d) * t * t * t)
}
fn profile(ring: usize) -> [f32; 4] {
    let i = (ring / SUBDIVISIONS).min(SECTIONS.len() - 2);
    let t = (ring - i * SUBDIVISIONS) as f32 / SUBDIVISIONS as f32;
    let a = SECTIONS[i.saturating_sub(1)];
    let b = SECTIONS[i];
    let c = SECTIONS[i + 1];
    let d = SECTIONS[(i + 2).min(SECTIONS.len() - 1)];
    [
        b[0] + (c[0] - b[0]) * t,
        cubic(a[1], b[1], c[1], d[1], t).max(0.001),
        cubic(a[2], b[2], c[2], d[2], t).max(0.001),
        cubic(a[3], b[3], c[3], d[3], t),
    ]
}
fn g(value: f32, centre: f32, width: f32) -> f32 {
    let t = (value - centre) / width;
    (-t * t).exp()
}
fn morph(character: &Character, field: Morph) -> f32 {
    f32::from(character.morph(field)) / 1000.0
}
fn position(character: &Character, ring: usize, side: usize) -> [f32; 3] {
    let [y, rx, rz, centre] = profile(ring);
    // Exactly duplicate the UV seam, including negative-zero representation.
    let (sin, cos) = if side == SIDES || side == 0 {
        (0.0, -1.0)
    } else {
        (PI + TAU * side as f32 / SIDES as f32).sin_cos()
    };
    let x = rx * sin;
    let front = cos.max(0.0).powi(4);
    let yaw = x.abs();
    let eye = 0.034 + morph(character, Morph::EyeSpacing) * 0.006;
    let brow_y = 1.682 + morph(character, Morph::BrowHeight) * 0.009;
    let nose_w = 0.015 * (1.0 + morph(character, Morph::NoseWidth) * 0.32);
    // Facial landmarks are embedded in the continuous front surface. The
    // separate eyeball meshes, mouth cavity and distinct pinna topology are later work.
    let features = 0.015*g(x,0.0,nose_w*0.78)*g(y,1.651,0.029) // nasal bridge
        +0.018*g(x,0.0,nose_w)*g(y,1.631,0.011) // nasal tip
        +0.007*g(yaw,nose_w,0.008)*g(y,1.623,0.008) // alae
        -0.012*g(yaw,eye,0.020)*g(y,1.666,0.011) // orbital recesses
        +0.008*g(yaw,eye,0.026)*g(y,brow_y,0.008) // brow ridge
        +0.007*g(yaw,0.049,0.020)*g(y,1.634,0.020) // cheek plane
        +0.006*g(x,0.0,0.029)*g(y,1.601,0.0055) // upper lip
        +0.008*g(x,0.0,0.031)*g(y,1.590,0.006) // lower lip
        -0.003*g(x,0.0,0.036)*g(y,1.596,0.0025) // lip division
        +(0.009+0.008*morph(character,Morph::ChinDepth))*g(x,0.0,0.032)*g(y,1.570,0.014);
    let head_weight = g(y, 1.675, 0.108);
    let jaw_weight = g(y, 1.585, 0.035);
    let shoulder_weight = g(y, 1.37, 0.053);
    let width = 1.0
        + 0.18 * morph(character, Morph::HeadWidth) * head_weight
        + 0.23 * morph(character, Morph::JawWidth) * jaw_weight
        + 0.25 * morph(character, Morph::ShoulderWidth) * shoulder_weight;
    let ear = sin * g(cos, -0.14, 0.19) * (0.014 * g(y, 1.653, 0.024) - 0.005 * g(y, 1.647, 0.010));
    [
        x * width + ear,
        vertical_position(character, y),
        centre + rz * cos + front * features,
    ]
}
fn vertical_position(character: &Character, y: f32) -> f32 {
    (y + 0.028 * g(y, 1.40, 0.085) - 0.009 * g(y, 1.79, 0.063))
        * (1.0 + 0.10 * morph(character, Morph::Height))
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn unit(a: [f32; 3]) -> [f32; 3] {
    let mag = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    a.map(|x| x / mag)
}

/// Closed shared-topology bust. UV seams duplicate vertices, not geometry.
/// Coordinates are presentation data; logical state is quantized in the engine.
pub fn bust(character: &Character) -> Mesh {
    let stride = SIDES + 1;
    let mut positions = Vec::with_capacity(RINGS * stride + 2);
    let mut uvs = Vec::with_capacity(positions.capacity());
    for ring in 0..RINGS {
        for side in 0..=SIDES {
            positions.push(position(character, ring, side));
            uvs.push([side as f32 / SIDES as f32, ring as f32 / (RINGS - 1) as f32]);
        }
    }
    let bottom = positions.len() as u32;
    let top = bottom + 1;
    positions.push([
        0.0,
        vertical_position(character, SECTIONS[0][0]),
        SECTIONS[0][3],
    ]);
    uvs.push([0.5, 0.0]);
    positions.push([
        0.0,
        vertical_position(character, 1.791),
        SECTIONS[SECTIONS.len() - 1][3],
    ]);
    uvs.push([0.5, 1.0]);
    let mut indices = Vec::with_capacity((RINGS - 1) * SIDES * 6 + 6 * SIDES);
    for ring in 0..RINGS - 1 {
        for side in 0..SIDES {
            let a = (ring * stride + side) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            indices.extend([a, b, c, b, d, c]);
        }
    }
    for side in 0..SIDES {
        let a = side as u32;
        indices.extend([bottom, a + 1, a]);
        let c = ((RINGS - 1) * stride + side) as u32;
        indices.extend([top, c, c + 1]);
    }
    let mut normals = vec![[0.0; 3]; positions.len()];
    for tri in indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| i as usize);
        let normal = cross(
            sub(positions[b], positions[a]),
            sub(positions[c], positions[a]),
        );
        for i in [a, b, c] {
            normals[i] = add(normals[i], normal);
        }
    }
    for ring in 0..RINGS {
        let a = ring * stride;
        let b = a + SIDES;
        let n = add(normals[a], normals[b]);
        normals[a] = n;
        normals[b] = n;
    }
    for v in &mut normals {
        *v = unit(*v);
    }
    Mesh {
        positions,
        normals,
        uvs,
        indices,
    }
}

/// GLB 2.0 with a single PBR skin material and indexed triangles. The
/// editable project remains the source of truth; this export is a snapshot.
pub fn glb(character: &Character) -> Vec<u8> {
    encode_glb(character, &bust(character), "bust pilot", "Original bust")
}

/// Static snapshot of the connected standing-body geometry pilot.
pub fn body_glb(character: &Character) -> Vec<u8> {
    encode_glb(
        character,
        &standing_body(character),
        "standing body pilot",
        "Original standing body",
    )
}

fn encode_glb(character: &Character, mesh: &Mesh, label: &str, name: &str) -> Vec<u8> {
    let mut bin = Vec::new();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &mesh.positions {
        for j in 0..3 {
            min[j] = min[j].min(p[j]);
            max[j] = max[j].max(p[j]);
            bin.extend(p[j].to_le_bytes());
        }
    }
    let normal_offset = bin.len();
    for n in &mesh.normals {
        for v in n {
            bin.extend(v.to_le_bytes());
        }
    }
    let uv_offset = bin.len();
    for uv in &mesh.uvs {
        for v in uv {
            bin.extend(v.to_le_bytes());
        }
    }
    let idx_offset = bin.len();
    for i in &mesh.indices {
        bin.extend(i.to_le_bytes());
    }
    // Original neutral studio palette (linear RGB). Texture and subsurface
    // scattering are later work; do not copy proprietary material values.
    const SKIN: [[f32; 3]; 8] = [
        [0.57, 0.34, 0.24],
        [0.82, 0.60, 0.48],
        [0.70, 0.46, 0.34],
        [0.48, 0.27, 0.17],
        [0.33, 0.17, 0.10],
        [0.20, 0.09, 0.045],
        [0.13, 0.055, 0.030],
        [0.68, 0.51, 0.39],
    ];
    let [r, g, b] = SKIN[character.appearance(Appearance::Skin) as usize];
    let n = mesh.positions.len();
    let count = mesh.indices.len();
    let size = bin.len();
    let json = format!(
        r#"{{"asset":{{"version":"2.0","generator":"Formwright original {label}"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"name":"{name}"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2}},"indices":3,"material":0}}]}}],"materials":[{{"name":"Skin palette","pbrMetallicRoughness":{{"baseColorFactor":[{r},{g},{b},1],"metallicFactor":0,"roughnessFactor":0.66}}}}],"buffers":[{{"byteLength":{size}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":{normal_offset},"target":34962}},{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{normal_offset},"target":34962}},{{"buffer":0,"byteOffset":{uv_offset},"byteLength":{},"target":34962}},{{"buffer":0,"byteOffset":{idx_offset},"byteLength":{},"target":34963}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":{n},"type":"VEC3","min":{min:?},"max":{max:?}}},{{"bufferView":1,"componentType":5126,"count":{n},"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":{n},"type":"VEC2"}},{{"bufferView":3,"componentType":5125,"count":{count},"type":"SCALAR"}}]}}"#,
        idx_offset - uv_offset,
        size - idx_offset
    );
    let mut json = json.into_bytes();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut out = Vec::with_capacity(28 + json.len() + bin.len());
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(((28 + json.len() + bin.len()) as u32).to_le_bytes());
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(json);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(bin);
    out
}

mod body;
pub use body::standing_body;
