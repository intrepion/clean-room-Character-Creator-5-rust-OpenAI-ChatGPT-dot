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
// Original closed-mouth expression. Both corners lift or lower while
// the center stays anchored; the same curve drives relief and lip ribbons.
fn smile_curve(character: &Character, u: f32) -> f32 {
    let smile = morph(character, Morph::Smile);
    if smile == 0. {
        0.
    } else {
        0.006 * smile * u.clamp(-1., 1.).powi(2)
    }
}
fn position(
    character: &Character,
    [y, rx, rz, centre]: [f32; 4],
    (sin, cos): (f32, f32),
) -> [f32; 3] {
    let x = rx * sin;
    let front = cos.max(0.0).powi(4);
    let yaw = x.abs();
    let eye = 0.034 + morph(character, Morph::EyeSpacing) * 0.006;
    let brow_y = 1.682 + morph(character, Morph::BrowHeight) * 0.009;
    let nose_w = 0.015 * (1.0 + morph(character, Morph::NoseWidth) * 0.32);
    // Facial landmarks are embedded in the continuous front surface. The
    // separate eyeball meshes are exported by scene; a true mouth cavity
    // and distinct pinna topology are later work.
    let projection = 1. + 0.32 * morph(character, Morph::NoseProjection);
    let mouth_scale = 1. + 0.20 * morph(character, Morph::MouthWidth);
    let lip_fullness = 1. + 0.40 * morph(character, Morph::LipFullness);
    let lip_y = y - smile_curve(character, x / (0.028 * mouth_scale));
    let smile = morph(character, Morph::Smile);
    let cheek_expression = if smile == 0. {
        0.
    } else {
        0.004 * smile * g(yaw, 0.048, 0.022) * g(y, 1.625, 0.024)
    };
    // The upper lip meets the underside of the nose through paired
    // philtral ridges and a shallow central groove, not a flat cylinder.
    // Keep this local to the face, with soft tapered ends; the narrow
    // relief follows mouth width and the shared expression curve.
    let philtrum = if (1.594..=1.625).contains(&y) {
        let ridge = 0.0048 * mouth_scale;
        let fade = g(lip_y, 1.609, 0.006);
        (0.0025 * g(yaw, ridge, 0.0038) - 0.0016 * g(x, 0., 0.0032)) * fade
    } else {
        0.
    };
    // The cheek-to-mouth transition is a shallow paired nasolabial
    // crease curving outward from the nasal ala toward each mouth corner.
    // The endpoints taper into the continuous surface. A smile deepens
    // the crease; nose and mouth widths move the corresponding ends.
    let cheek_fold = if (1.594..=1.626).contains(&y) {
        let t = ((1.626 - y) / 0.032).clamp(0., 1.);
        let line = nose_w * 1.27 * (1. - t) + 0.039 * mouth_scale * t;
        let fade = (PI * t).sin().powi(2);
        let depth = (0.0046 + 0.0014 * smile) * g(yaw, line, 0.0044);
        let rim = 0.0012 * g(yaw, line + 0.0085, 0.0055);
        (rim - depth) * fade
    } else {
        0.
    };
    // A shallow lower-orbit transition from the medial lower lid to
    // the upper lateral cheek. It follows the eye spacing, softens
    // into the continuous face at both ends; attached eyelid follows.
    let tear_trough = if (1.634..=1.661).contains(&y) {
        let t = (1.661 - y) / 0.027;
        let line = eye - 0.012 + 0.026 * t;
        let taper = (PI * t).sin().powi(2);
        -0.0044 * g(yaw, line, 0.0048) * taper * cos.max(0.).powi(2)
    } else {
        0.
    };
    // A softly recessed nasion separates the forehead from the nasal
    // bridge. Limit to the central root so the paired orbital rims,
    // nasal tip and expression attachments retain their authored shape.
    let nasion = if (1.666..=1.697).contains(&y) {
        -0.0048 * g(x, 0., 0.011) * g(y, 1.6815, 0.0075)
    } else {
        0.
    };
    // The lower lip transitions into the chin through a soft central
    // mentolabial fold; the lateral jaw and lip rim stay continuous.
    let mentolabial = if (1.568..=1.590).contains(&y) {
        -0.0023 * g(x, 0., 0.020) * g(y, 1.5795, 0.0065)
    } else {
        0.
    };
    let features = mentolabial+nasion+philtrum+cheek_fold+0.015*g(x,0.0,nose_w*0.78)*g(y,1.651,0.029)*projection // nasal bridge
        +0.018*g(x,0.0,nose_w)*g(y,1.631,0.011)*projection // nasal tip
        +0.007*g(yaw,nose_w,0.008)*g(y,1.623,0.008)*projection // alae
        -0.006*g(yaw,nose_w*0.70,0.0045)*g(y,1.6195,0.0045)*projection // paired nasal base recesses
        +0.0058*g(x,0.,0.0045)*g(y,1.61975,0.0048)*projection // central columella
        -0.0034*g(yaw,nose_w*1.33,0.0038)*g(y,1.627,0.008)*projection // outer alar fold
        -0.012*g(yaw,eye,0.020)*g(y,1.666,0.011) // orbital recesses
        +0.008*g(yaw,eye,0.026)*g(y,brow_y,0.008) // brow ridge
        +0.007*g(yaw,0.049,0.020)*g(y,1.634,0.020)+cheek_expression // cheek plane
        +0.006*g(x/mouth_scale,0.0,0.029)*g(lip_y,1.601,0.0055*lip_fullness)*lip_fullness // upper lip
        +0.008*g(x/mouth_scale,0.0,0.031)*g(lip_y,1.590,0.006*lip_fullness)*lip_fullness // lower lip
        -0.003*g(x/mouth_scale,0.0,0.036)*g(lip_y,1.596,0.0025) // lip division
        +(0.009+0.008*morph(character,Morph::ChinDepth))*g(x,0.0,0.032)*g(y,1.570,0.014);
    // Sculpt the lateral cheek plane rather than inflating a round skull.
    // The soft recess below the cheekbone is shallower on fuller faces.
    // Local front/side relief fades out before the orbital rim and jaw.
    let malar_relief = if (1.575..=1.675).contains(&y) {
        let fullness = morph(character, Morph::BodyMass);
        let ridge = 0.008 * g(yaw, 0.052, 0.017) * g(y, 1.639, 0.014);
        let recess = 0.006 * (1. - 0.45 * fullness) * g(yaw, 0.050, 0.018) * g(y, 1.612, 0.015);
        (ridge - recess) * cos.max(0.).powi(2)
    } else {
        0.
    };
    // Paired sternocleidomastoid paths converge toward the medial
    // clavicle at the base and spread toward the jaw. The soft
    // suprasternal recess and subtle central laryngeal prominence
    // remain continuous with the original shoulder and chin surface.
    let neck_detail = if (1.38..=1.55).contains(&y) {
        let tendon_x = 0.016 + (y - 1.445) * 0.21;
        let tendon = 0.006 * g(yaw, tendon_x, 0.010) * g(y, 1.49, 0.033);
        let notch = -0.0045 * g(x, 0., 0.015) * g(y, 1.448, 0.012);
        let larynx = 0.0027 * g(x, 0., 0.017) * g(y, 1.497, 0.010);
        let fade = g(y, 1.487, 0.036);
        let clavicle = 0.005 * g(y, 1.409 + yaw * 0.13, 0.011) * g(yaw, 0.068, 0.052);
        let throat = (tendon + notch + larynx) * fade;
        (throat + clavicle) * cos.max(0.).powi(2)
    } else {
        0.
    };
    // Continuous upper sternum fill blends the bust base into the front torso.
    let upper_sternum = 0.013 * g(y, 1.340, 0.025) * cos.max(0.).powi(2);
    let head_weight = g(y, 1.675, 0.108);
    let jaw_weight = g(y, 1.585, 0.035);
    let shoulder_weight = g(y, 1.37, 0.053);
    let width = 1.0
        + 0.18 * morph(character, Morph::HeadWidth) * head_weight
        + 0.23 * morph(character, Morph::JawWidth) * jaw_weight
        + 0.25 * morph(character, Morph::ShoulderWidth) * shoulder_weight;
    // Original ear relief on the lateral skull: a tilted oval helix,
    // recessed concha, inner antihelix ridge, front tragus and softer lobe.
    // The continuous head atlas is preserved; there is no open ear canal.
    let v = (y - 1.650) / 0.031;
    let u = (cos + 0.16 + 0.07 * v) / 0.20;
    let radius = (u * u + v * v).sqrt();
    let relief = 0.012 * g(radius, 0.0, 0.90)
        + 0.012 * g(radius, 0.78, 0.32)
        + 0.012 * g(u.abs(), 0.67, 0.34) * g(v, 0., 0.85)
        - 0.0105 * g(radius, 0.0, 0.40)
        + 0.007 * g(u, -0.29, 0.20) * g(v, 0.30, 0.36)
        + 0.007 * g(u, 0.56, 0.28) * g(v, -0.17, 0.21)
        + 0.005 * g(u, 0.03, 0.36) * g(v, -0.99, 0.35);
    // Compact the external pinna while retaining a useful signed range.
    let ear = 0.59
        * (1. + 0.35 * morph(character, Morph::EarProjection))
        * sin
        * relief.min(0.022 * g(v, 0., 1.12));
    // The lateral mandibular angle sits below the ear, distinct from the
    // forward chin. A softly recessed transition tapers into the neck.
    let mandible = if (1.535..=1.601).contains(&y) {
        let jaw_scale = 1. + 0.30 * morph(character, Morph::JawWidth);
        let angle = 0.006 * g(y, 1.571, 0.010) * g(cos, -0.05, 0.44);
        let underjaw = 0.0012 * g(y, 1.551, 0.010) * g(cos, 0.20, 0.50);
        jaw_scale * sin * (angle - underjaw)
    } else {
        0.
    };
    let jaw = morph(character, Morph::JawOpening);
    // A modest signed lower-jaw deformation, localized below the mouth.
    // Positive opens; negative presses the lips. The upper skull stays fixed.
    let jaw_motion = jaw
        * (if jaw >= 0. { 0.010 } else { 0.002 })
        * g(y, 1.566, 0.024)
        * (0.55 + 0.45 * cos.max(0.));
    let mut point = [
        x * width + ear + mandible,
        vertical_position(character, y)
            - jaw_motion * (1. + 0.10 * morph(character, Morph::Height)),
        centre
            + rz * cos
            + front * features
            + tear_trough
            + malar_relief
            + neck_detail
            + upper_sternum,
    ];
    // Independently alter the neck's elliptical girth. Smoothly taper
    // to zero at the shoulder base and beneath the mandible; keep head,
    // clavicle, vertical length and every other authored control intact.
    let neck = morph(character, Morph::NeckWidth);
    if neck != 0. && (1.40..1.55).contains(&y) {
        let amount = neck * (PI * (y - 1.40) / 0.15).sin().powi(2);
        point[0] *= 1. + 0.25 * amount;
        point[2] = centre + (point[2] - centre) * (1. + 0.21 * amount);
    }
    point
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
    // The profile is ring-local and angular samples are shared by every
    // ring. Keep their evaluation order and UV-seam values unchanged.
    let angles: [(f32, f32); SIDES + 1] = std::array::from_fn(|side| {
        if side == SIDES || side == 0 {
            (0.0, -1.0)
        } else {
            (PI + TAU * side as f32 / SIDES as f32).sin_cos()
        }
    });
    for ring in 0..RINGS {
        let ring_profile = profile(ring);
        for (side, angle) in angles.into_iter().enumerate() {
            positions.push(position(character, ring_profile, angle));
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

/// Editable unposed, unclothed rest cage with two independently evaluated
/// shape endpoints. Existing rendered and skinned exports remain separate.
pub fn body_morph_glb(character: &Character, field: Morph) -> Option<Vec<u8>> {
    let base = standing_body(character);
    let mut editor = formwright_engine::Editor::new(character.clone());
    let endpoints = [-1000, 1000].map(|value| {
        editor
            .apply(formwright_engine::Command::SetMorph(field, value))
            .expect("bounded morph endpoint");
        standing_body(editor.character())
    });
    let material = Material {
        name: "Skin palette",
        color: skin_color(character),
        roughness: 0.66,
    };
    scene::encode_cage_morph(&base, &material, field, &endpoints)
}

fn encode_glb(character: &Character, mesh: &Mesh, label: &str, name: &str) -> Vec<u8> {
    let material = Material {
        name: "Skin palette",
        color: skin_color(character),
        roughness: 0.66,
    };
    scene::encode_parts(
        &format!("Formwright original {label}"),
        name,
        [(mesh, &material)],
    )
}

mod body;
pub use body::standing_body;

mod hair;
mod outfit;
mod pose;
pub use pose::{foot_view_target, hand_view_target, lower_body_view_target, rig_dimensions_mm};
mod scene;
pub use scene::{
    Material, Part, Scene, character_glb, character_scene, expression_rigged_character_glb,
    face_view_target, rigged_character_glb, tinted_body_glb,
};

fn skin_color(character: &Character) -> [f32; 3] {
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
    SKIN[character.appearance(Appearance::Skin) as usize]
}
