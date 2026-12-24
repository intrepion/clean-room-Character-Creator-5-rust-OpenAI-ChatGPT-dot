//! Original sculpted scalp shells with asymmetric hairlines and subtle
//! directional relief. This is fixed geometry, not simulated individual hair.
use crate::outfit::reference_body;
use crate::{Material, Mesh, Part, add, cross, g, sub, unit};
use formwright_engine::{Appearance, Character};
use std::{collections::BTreeMap, f32::consts::TAU};

#[derive(Clone, Copy)]
struct Style {
    front: f32,
    back: f32,
    volume: f32,
    flow: f32,
    coiled: bool,
    bob: bool,
    color: [f32; 3],
}
const STYLES: [Style; 6] = [
    Style {
        front: 1.723,
        back: 1.625,
        volume: 0.012,
        flow: 0.5,
        coiled: false,
        bob: false,
        color: [0.025, 0.019, 0.015],
    },
    Style {
        front: 1.710,
        back: 1.600,
        volume: 0.022,
        flow: -0.9,
        coiled: false,
        bob: false,
        color: [0.16, 0.073, 0.035],
    },
    Style {
        front: 1.701,
        back: 1.582,
        volume: 0.021,
        flow: 0.9,
        coiled: false,
        bob: false,
        color: [0.28, 0.083, 0.033],
    },
    Style {
        front: 1.737,
        back: 1.635,
        volume: 0.008,
        flow: -0.3,
        coiled: false,
        bob: false,
        color: [0.47, 0.43, 0.37],
    },
    // Original compact coiled crop: rounded lobes rather than combed arcs.
    Style {
        front: 1.719,
        back: 1.624,
        volume: 0.019,
        flow: 0.0,
        coiled: true,
        bob: false,
        color: [0.055, 0.031, 0.022],
    },
    // Original jaw-length rounded bob, with an open face and covered ears.
    Style {
        front: 1.715,
        back: 1.566,
        volume: 0.030,
        flow: 0.85,
        coiled: false,
        bob: true,
        color: [0.105, 0.049, 0.026],
    },
];
// Style-default preserves every prior fixture exactly; overrides select
// original linear RGB pigments independently of sculpted geometry.
fn hair_color(character: &Character) -> [f32; 3] {
    const COLORS: [[f32; 3]; 5] = [
        [0.025, 0.019, 0.015],
        [0.16, 0.073, 0.035],
        [0.28, 0.083, 0.033],
        [0.59, 0.35, 0.13],
        [0.47, 0.43, 0.37],
    ];
    let color = character.appearance(Appearance::HairColor);
    if color == 0 {
        STYLES[character.appearance(Appearance::Hair) as usize].color
    } else {
        COLORS[(color - 1) as usize]
    }
}
pub(crate) fn brow_color(character: &Character) -> [f32; 3] {
    hair_color(character).map(|v| v * 0.68)
}
fn hairline(style: Style, [x, _, z]: [f32; 3]) -> f32 {
    let front = (z / (x.abs() + z.abs() + 0.01)).clamp(-1., 1.);
    if style.bob {
        let opening = ((front - 0.13) / 0.40).clamp(0., 1.);
        let easing = opening * opening * (3. - 2. * opening);
        return style.back + (style.front - style.back) * easing + 0.003 * x / 0.09;
    }
    let temple = 0.009 * (1. - front.abs());
    // Shorter styles reveal more forehead and curve upward around the
    // frontal temple corners. Longer swept styles retain a lower fringe.
    let front_blend = ((front - 0.15) / 0.32).clamp(0., 1.);
    let front_weight = front_blend.powi(2) * (3. - 2. * front_blend);
    let corner = (x.abs() / 0.07).clamp(0., 1.);
    let corner_squared = corner.powi(2);
    let corner_ease = 3. - 2. * corner;
    let rise_limit = 0.014 - 0.20 * style.volume;
    let rise = rise_limit * corner_squared * corner_ease;
    let frontal_rim = style.front - 0.006 + rise;
    // Blend a shallow continuous frontal arc into the side and nape.
    // This avoids two isolated peaks at the frontal temple corners.
    let side_rim = style.back + (style.front - style.back) * (front + 1.) * 0.5 + temple;
    // Lift the side hairline around the authored ear helix, fading
    // smoothly into the nape and temple.
    let ear_notch = g(z, -0.018, 0.036) * g(x.abs(), 0.092, 0.050);
    let asymmetry = 0.006 * style.flow * x / 0.09;
    let front_offset = (frontal_rim - side_rim) * front_weight;
    let baseline = side_rim + front_offset + asymmetry;
    baseline + (1.705 - baseline).max(0.) * ear_notch
}
// A mirrored spatial field follows the swept crown across its UV pole.
// Sampling canonical bind positions avoids infinitely compressed angular
// stripes and aligns the pigment ridges with the actual sculpted locks.
fn sweep_phase(style: Style, [x, y, z]: [f32; 3]) -> f32 {
    let side = style.flow.signum() * x;
    let across = side + 0.28 * z + 1.7 * (z - 0.015).powi(2) - 0.10 * (y - 1.75);
    130. * across + 0.45 * (z * 24. + side * 9.).sin()
}
// Continuous scalar across the canonical scalp, with no angular singularity
// or world-space motion as the character morphs and poses.
fn coil_field([x, y, z]: [f32; 3]) -> f32 {
    let a = (210. * x + 0.35 * (38. * z).sin()).cos();
    let b = (235. * (y - 1.70)).cos();
    let c = (220. * z + 0.25 * (34. * x).cos()).cos();
    (a * b + b * c + c * a) / 3.
}
fn clearance(style: Style, p: [f32; 3]) -> f32 {
    let [x, y, z] = p;
    let rim = ((y - hairline(style, p)) / 0.045).clamp(0., 1.);
    let crown = g(y, 1.754, 0.064);
    let flow = if style.coiled {
        coil_field(p)
    } else if style.flow.abs() > 0.8 {
        sweep_phase(style, p).cos()
    } else {
        (x * 110. + z * 75. * style.flow + (y - 1.7) * 40.).sin()
    };
    // Taper the cut edge toward the actual scalp instead of carrying the
    // full shell stand-off around the exposed hairline. Crown volume and
    // directional locks are unchanged when the rim blend reaches one.
    let edge_clearance = 0.0009 + 0.0016 * rim * rim * (3. - 2. * rim);
    let swept_part = if style.flow.abs() > 0.8 {
        // A mirrored, gently diagonal part in the two swept styles.
        // Reduce only raised crown volume, preserving positive scalp
        // clearance and the original clipped edge and UV topology.
        let line = style.flow.signum() * (0.026 + 0.12 * (z - 0.02));
        1. - 0.70 * g(x, line, 0.0065) * g(y, 1.767, 0.036)
    } else {
        1.
    };
    edge_clearance + rim * style.volume * crown * (0.80 + 0.20 * flow) * swept_part
}
fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t)
}
fn append_vertex(
    mesh: &mut Mesh,
    body: &Mesh,
    reference: &Mesh,
    style: Style,
    a: u32,
    b: u32,
    t: f32,
) -> (u32, [f32; 3]) {
    let (a, b) = (a as usize, b as usize);
    let p = lerp(body.positions[a], body.positions[b], t);
    let n = unit(lerp(body.normals[a], body.normals[b], t));
    let reference_p = lerp(reference.positions[a], reference.positions[b], t);
    let (n, h) = if style.bob {
        let [x, y, z] = reference_p;
        // Use a stable radial direction instead of the ear's locally
        // concave normal. Leave a rounded curtain over the lateral jaw.
        let radial = unit([x, (y - 1.68).max(0.), z + 0.012]);
        let crown = ((y - 1.69) / 0.08).clamp(0., 1.);
        let direction = unit(lerp(radial, n, crown));
        let phase = sweep_phase(style, reference_p);
        let locks = 0.5 + 0.5 * phase.cos();
        let front = z / (x.abs() + z.abs() + 0.01);
        let frontal = ((front - 0.20) / 0.36).clamp(0., 1.);
        let frontal = frontal * frontal * (3. - 2. * frontal);
        let rise = ((y - hairline(style, reference_p)) / 0.040).clamp(0., 1.);
        let rise = rise * rise * (3. - 2. * rise);
        let free_volume = 0.010 + 0.022 * g(y, 1.625, 0.065) + 0.006 * locks;
        let volume = 0.001 + (free_volume - 0.001) * (1. - frontal * (1. - rise));
        (direction, volume)
    } else {
        (n, clearance(style, reference_p))
    };
    let id = mesh.positions.len() as u32;
    mesh.positions
        .push(std::array::from_fn(|j| p[j] + n[j] * h));
    mesh.normals.push([0.; 3]);
    mesh.uvs.push(lerp(body.uvs[a], body.uvs[b], t));
    (id, reference_p)
}
// Bind-space pigment follows the sculpted style, not the palette or pose.
// Mirroring the periodic atlas gives the opposite sweep without seams.
fn sweep_pigment(style: Style, p: [f32; 3], v: f32) -> [u8; 4] {
    let phase = sweep_phase(style, p);
    let lock = (0.5 + 0.5 * phase.cos()).powi(2);
    let broad = 0.5 + 0.5 * (0.42 * phase).cos();
    // The closed polar cap shares an atlas sample with the last ring.
    // Fade pigment contrast smoothly there so both physical surfaces
    // have the same color at that intentionally duplicated UV.
    let t = ((1. - v) / 0.13).clamp(0., 1.);
    let fade = t * t * (3. - 2. * t);
    let shade = 0.83 + fade * (0.70 + 0.27 * lock + 0.03 * broad - 0.83);
    let tint = (shade * 255.).round() as u8;
    [tint, tint, tint, 255]
}
fn coil_pigment(p: [f32; 3], v: f32) -> [u8; 4] {
    let lobe = (0.5 + 0.5 * coil_field(p)).powi(2);
    let t = ((1. - v) / 0.13).clamp(0., 1.);
    let fade = t * t * (3. - 2. * t);
    let tint = ((0.83 + fade * (0.70 + 0.30 * lobe - 0.83)) * 255.).round() as u8;
    [tint, tint, tint, 255]
}
fn crop_pigment([u, v]: [f32; 2]) -> [u8; 4] {
    let u = u.rem_euclid(1.);
    let (frequency, drift, base, amplitude) = (31., 0.7, 0.78, 0.14);
    let phase = TAU * (frequency * u + drift * v + 0.16 * (TAU * (3. * u + v)).sin());
    let lock = (0.5 + 0.5 * phase.cos()).powi(2);
    let broad = 0.5 + 0.5 * (TAU * (5. * u - 1.4 * v)).cos();
    let tint = ((base + amplitude * lock + (1. - base - amplitude) * broad) * 255.).round() as u8;
    [tint, tint, tint, 255]
}
pub(crate) fn hair_part(body: &Mesh, character: &Character) -> Part {
    hair_part_with_style(
        body,
        character,
        character.appearance(Appearance::Hair) as usize,
    )
}
fn hair_part_with_style(body: &Mesh, character: &Character, style_index: usize) -> Part {
    let reference = reference_body();
    assert_eq!(body.indices, reference.indices);
    let style = STYLES[style_index];
    let mut mesh = Mesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    let mut tints = Vec::new();
    let mut append = |mesh: &mut Mesh, a, b, t| {
        let (id, canonical) = append_vertex(mesh, body, reference, style, a, b, t);
        if style_index != 0 {
            tints.push(if style.coiled {
                coil_pigment(canonical, mesh.uvs[id as usize][1])
            } else if style_index == 3 {
                crop_pigment(mesh.uvs[id as usize])
            } else {
                sweep_pigment(style, canonical, mesh.uvs[id as usize][1])
            });
        }
        id
    };
    let mut map = vec![u32::MAX; body.positions.len()];
    let distances: Vec<_> = reference
        .positions
        .iter()
        .map(|&p| p[1] - hairline(style, p))
        .collect();
    let mut edge_map = BTreeMap::<(u32, u32), u32>::new();
    // Clip each source triangle at the neutral scalp contour. Shared edges
    // have one interpolated vertex regardless of traversal direction.
    for &t in body.indices.as_chunks::<3>().0 {
        let mut polygon = [0u32; 4];
        let mut count = 0usize;
        for j in 0..3 {
            let a = t[j];
            let b = t[(j + 1) % 3];
            let da = distances[a as usize];
            let db = distances[b as usize];
            if da >= 0. {
                let i = a as usize;
                if map[i] == u32::MAX {
                    map[i] = append(&mut mesh, a, a, 0.);
                }
                polygon[count] = map[i];
                count += 1;
            }
            if (da >= 0.) != (db >= 0.) {
                let (lo, hi) = (a.min(b), a.max(b));
                let cut = *edge_map.entry((lo, hi)).or_insert_with(|| {
                    let d = distances[lo as usize];
                    let u = (d / (d - distances[hi as usize])).clamp(0.0001, 0.9999);
                    append(&mut mesh, lo, hi, u)
                });
                polygon[count] = cut;
                count += 1;
            }
        }
        for j in 1..count.saturating_sub(1) {
            mesh.indices
                .extend([polygon[0], polygon[j], polygon[j + 1]]);
        }
    }
    // Compute new normals from the actual raised shell, including its original
    // directional relief. Skin normals alone would shade the relief as flat.
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| i as usize);
        let n = cross(
            sub(mesh.positions[b], mesh.positions[a]),
            sub(mesh.positions[c], mesh.positions[a]),
        );
        for i in [a, b, c] {
            mesh.normals[i] = add(mesh.normals[i], n);
        }
    }
    for n in &mut mesh.normals {
        *n = unit(*n);
    }
    // The default crop remains byte-exact. Sweeps have broader directional
    // locks and a satin finish; close crop has finer, lower-contrast grain.
    let tints = (style_index != 0).then_some(tints);
    Part {
        tints,
        mesh,
        material: Material {
            name: "Original sculpted hair",
            color: hair_color(character),
            roughness: match style_index {
                0 => 0.68,
                3 => 0.80,
                4 => 0.78,
                _ => 0.58,
            },
        },
    }
}

#[cfg(test)]
mod longer_hair_tests {
    use super::*;

    #[test]
    fn bob_frontal_rim_meets_scalp() {
        let reference = reference_body();
        let style = STYLES[5];
        let mut samples = 0;
        let mut mesh = Mesh {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        };
        for &[a, b, c] in reference.indices.as_chunks::<3>().0 {
            for (a, b) in [(a, b), (b, c), (c, a)] {
                let first = reference.positions[a as usize];
                let second = reference.positions[b as usize];
                let da = first[1] - hairline(style, first);
                let db = second[1] - hairline(style, second);
                if (da >= 0.) == (db >= 0.) {
                    continue;
                }
                let u = (da / (da - db)).clamp(0.0001, 0.9999);
                let p = lerp(first, second, u);
                if p[2] / (p[0].abs() + p[2].abs() + 0.01) < 0.60 {
                    continue;
                }
                let (id, _) = append_vertex(&mut mesh, reference, reference, style, a, b, u);
                let delta = sub(mesh.positions[id as usize], p);
                let gap = delta.iter().map(|v| v * v).sum::<f32>().sqrt();
                assert!((0.0004..0.003).contains(&gap), "floating front rim: {gap}");
                samples += 1;
            }
        }
        assert!(samples > 20);
    }

    #[test]
    fn original_bob_reaches_jaw_without_covering_front_face() {
        let character = Character::default();
        let body = crate::standing_body(&character);
        let bob = hair_part_with_style(&body, &character, 5);
        let cap = hair_part_with_style(&body, &character, 0);
        assert!(bob.mesh.positions.len() > cap.mesh.positions.len());
        let side_reach = bob
            .mesh
            .positions
            .iter()
            .filter(|p| p[1] < 1.59)
            .map(|p| p[0].abs())
            .fold(0., f32::max);
        assert!(side_reach > 0.06);
        assert!(bob.mesh.positions.iter().all(|p| p[1] > 1.55));
        // A longer side and nape must not extend over the eyes or mouth.
        assert!(
            bob.mesh
                .positions
                .iter()
                .all(|p| !(p[1] < 1.69 && p[0].abs() < 0.05 && p[2] > 0.05))
        );
        assert!(bob.mesh.positions.iter().flatten().all(|x| x.is_finite()));
        assert!(
            bob.mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001)
        );
        let mut used = vec![false; bob.mesh.positions.len()];
        for &[a, b, c] in bob.mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = [a, b, c].map(|i| i as usize);
            let n = cross(
                sub(bob.mesh.positions[b], bob.mesh.positions[a]),
                sub(bob.mesh.positions[c], bob.mesh.positions[a]),
            );
            assert!(n.iter().map(|x| x * x).sum::<f32>() > 1e-26);
            for i in [a, b, c] {
                used[i] = true;
            }
        }
        assert!(used.into_iter().all(|v| v));
        assert_eq!(bob.tints.as_ref().unwrap().len(), bob.mesh.positions.len());
    }
}
