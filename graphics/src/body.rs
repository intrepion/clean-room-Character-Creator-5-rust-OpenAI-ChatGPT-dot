//! Connected neutral standing topology pilot. Face, hands, feet and UV
//! layout need further anatomical refinement before product acceptance.
use crate::{Mesh, RINGS, SIDES, add, bust, cross, g, morph, sub, unit};
use formwright_engine::{Character, Morph};
use std::f32::consts::{PI, TAU};

// Original descending torso cross-sections: Y, half-width, half-depth, Z centre.
const TORSO: [[f32; 4]; 11] = [
    [1.315, 0.155, 0.086, -0.008],
    [1.285, 0.150, 0.097, 0.000],
    [1.245, 0.146, 0.106, 0.006],
    [1.200, 0.139, 0.100, 0.003],
    [1.155, 0.129, 0.092, 0.000],
    [1.110, 0.119, 0.084, 0.000],
    [1.065, 0.121, 0.087, 0.000],
    [1.020, 0.136, 0.096, -0.004],
    [0.975, 0.151, 0.103, -0.009],
    [0.940, 0.163, 0.104, -0.009],
    [0.910, 0.167, 0.099, -0.007],
];
// Rib cage depth envelope (top to bottom, follows the torso atlas).
const CHEST_DEPTH: [f32; 11] = [0.0, 0.35, 0.85, 1.0, 0.75, 0.20, 0., 0., 0., 0., 0.];
// Descending leg profiles: Y, centre X, width, depth, centre Z.
const LEG: [[f32; 5]; 13] = [
    [0.840, 0.090, 0.071, 0.084, -0.004],
    [0.790, 0.092, 0.070, 0.080, 0.002],
    [0.710, 0.094, 0.065, 0.073, 0.005],
    [0.630, 0.095, 0.053, 0.056, 0.007],
    [0.560, 0.096, 0.042, 0.046, 0.012],
    [0.500, 0.096, 0.042, 0.044, 0.013],
    [0.435, 0.097, 0.045, 0.052, -0.008],
    [0.370, 0.098, 0.048, 0.055, -0.012],
    [0.280, 0.100, 0.036, 0.042, -0.010],
    [0.170, 0.101, 0.029, 0.035, -0.006],
    [0.095, 0.102, 0.032, 0.039, 0.009],
    [0.050, 0.102, 0.043, 0.095, 0.040],
    [0.015, 0.102, 0.043, 0.093, 0.038],
];
fn push(mesh: &mut Mesh, p: [f32; 3], uv: [f32; 2]) -> u32 {
    let id = mesh.positions.len() as u32;
    mesh.positions.push(p);
    mesh.uvs.push(uv);
    id
}
fn join(mesh: &mut Mesh, previous: &[u32], next: &[u32]) {
    assert_eq!(previous.len(), next.len());
    for j in 0..previous.len() {
        let k = (j + 1) % previous.len();
        let [a, b, c, d] = [previous[j], previous[k], next[j], next[k]];
        mesh.indices.extend([a, b, c, b, d, c]);
    }
}
fn join_torso(mesh: &mut Mesh, lower: u32, upper: u32, row: usize) {
    for j in 0..SIDES as u32 {
        if row < 3 && ((18..30).contains(&j) || (66..78).contains(&j)) {
            continue;
        }
        let [a, b, c, d] = [lower + j, lower + j + 1, upper + j, upper + j + 1];
        mesh.indices.extend([a, b, c, b, d, c]);
    }
}
// Medial longitudinal arch with lower heel and forefoot support pads.
// Positions are in the neutral foot atlas; the final height morph and
// leg-length transform apply consistently to the entire connected mesh.
fn plantar_height(x: f32, z: f32, sign: f32, hip: f32, mass: f32) -> f32 {
    let medial = ((0.102 * hip - sign * x) / (0.043 * mass * hip)).clamp(-1., 1.);
    let arch = 0.030 * g(z, 0.045, 0.043) * (0.12 + 0.88 * (0.5 + 0.5 * medial).powi(2));
    let heel_pad = 0.006 * g(z, -0.032, 0.029);
    let forefoot_pad = 0.006 * g(z, 0.110, 0.026);
    0.015 + arch - heel_pad - forefoot_pad
}
fn leg(
    mesh: &mut Mesh,
    boundary: &[u32],
    sign: f32,
    character: &Character,
    toes: &mut [[[f32; 3]; 9]],
) {
    let hip = 1.0 + 0.16 * morph(character, Morph::HipWidth);
    let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass);
    let height = 1.0 + 0.10 * morph(character, Morph::Height);
    let girth = morph(character, Morph::ThighGirth);
    let center_x = sign * 0.086 * hip;
    let angles: Vec<_> = boundary
        .iter()
        .map(|i| {
            let p = mesh.positions[*i as usize];
            (p[2] + 0.007).atan2(p[0] - center_x)
        })
        .collect();
    let mut prev = boundary.to_vec();
    let count = angles.len();
    // Both mirrored leg boundaries have the same increasing angle winding.
    // Gradually regularize the ring near the ankle, then use a fixed front
    // forefoot atlas (positive X to negative X) for the toe sockets.
    let phase = if sign < 0. { PI / 4. } else { -3. * PI / 4. };
    let front_start = if sign < 0. { 52 } else { 24 };
    for (row, [y, cx, rx, rz, cz]) in LEG.into_iter().enumerate() {
        // Preserve the hip seam and knee rings; the widest change is
        // centered on the thigh. Limit expansion on the medial side so
        // a fuller thigh remains separate from its opposite leg.
        let thigh = if girth != 0. && (0.56..0.84).contains(&y) {
            girth * (PI * (y - 0.56) / 0.28).sin().powi(2)
        } else {
            0.
        };
        let mut next = Vec::with_capacity(count);
        for (j, a) in angles.iter().enumerate() {
            let target = phase + TAU * j as f32 / count as f32;
            let blend = ((row as f32 - 7.) / 3.).clamp(0., 1.);
            let shift = (a - target + PI).rem_euclid(TAU) - PI;
            let angle = target + shift * (1. - blend);
            let (s, c) = angle.sin_cos();
            let front = (j + count - front_start) % count;
            let (dx, z) = if row >= 11 && front <= 21 {
                let t = front as f32 / 21.;
                let lateral = 1. - 2. * t;
                (
                    rx * mass * hip * lateral,
                    0.139 + 0.009 * (1. - lateral * lateral) * mass,
                )
            } else {
                // Patella, anterior tibial crest, posterior calf and
                // narrow Achilles contour on the same connected leg rings.
                // Relief stays clear of the hip junction and toe sockets.
                let relief = if (0.15..=0.79).contains(&y) {
                    let anterior = s.max(0.);
                    let posterior = (-s).max(0.);
                    let patella = 0.009 * g(y, 0.50, 0.031) * anterior.powi(6);
                    let tibia = 0.004 * g(y, 0.36, 0.105) * anterior.powi(8);
                    let calf = 0.009
                        * g(y, 0.37, 0.075)
                        * posterior.powi(2)
                        * (0.7 + 0.3 * g(c * sign, -0.30, 0.5));
                    let achilles = 0.003 * g(y, 0.17, 0.035) * posterior.powi(10);
                    mass * (patella + tibia - calf - achilles)
                } else {
                    0.
                };
                (rx * mass * hip * c, cz + rz * mass * s + relief)
            };
            let (dx, z) = if thigh == 0. {
                (dx, z)
            } else {
                let side_weight = 0.6 + 0.4 * c * sign;
                (
                    dx * (1. + 0.18 * thigh * side_weight),
                    cz + (z - cz) * (1. + 0.26 * thigh),
                )
            };
            let x = sign * cx * hip + dx;
            let nominal_y = if row == 11 && front <= 21 { 0.043 } else { y };
            let y = if row == 12 && front > 21 {
                // Keep the forefoot/toe socket edge exact while the
                // medial waist rises and the heel rounds toward the floor.
                let blend = ((0.139 - z) / 0.035).clamp(0., 1.);
                y + blend * (plantar_height(x, z, sign, hip, mass) - y)
            } else {
                nominal_y
            };
            next.push(push(
                mesh,
                [x, y * height, z],
                [j as f32 / count as f32, nominal_y / 1.8],
            ));
        }
        if row == 12 {
            // Remove the forward band, then close it with five tapered
            // connected toe sockets. Neighbor sockets share one vertical
            // web, just as the separately connected fingers share edges.
            for j in 0..count {
                if (j + count - front_start) % count < 21 {
                    continue;
                }
                let k = (j + 1) % count;
                let [a, b, c, d] = [prev[j], prev[k], next[j], next[k]];
                mesh.indices.extend([a, b, c, b, d, c]);
            }
            let cuts = if sign < 0. {
                [0, 5, 9, 13, 17, 21]
            } else {
                [0, 4, 8, 12, 16, 21]
            };
            let top = |j: usize| prev[(front_start + j) % count];
            let bottom = |j: usize| next[(front_start + j) % count];
            for i in 0..5 {
                let mut root: Vec<_> = (cuts[i]..=cuts[i + 1]).map(top).collect();
                root.extend((cuts[i]..=cuts[i + 1]).rev().map(bottom));
                let anatomical = if sign < 0. { i } else { 4 - i };
                let length = [0.052, 0.047, 0.041, 0.037, 0.034][anatomical] * mass;
                let width = [0.0105, 0.0083, 0.0086, 0.0080, 0.0076][anatomical] * mass * hip;
                let depth = [0.012, 0.0102, 0.0095, 0.0086, 0.0078][anatomical] * mass;
                let spread = 0.09 * (1. - i as f32 * 0.5);
                let direction = unit([spread, -0.06, 1.]);
                let across = unit(cross([0., 1., 0.], direction));
                let start = mesh.positions.len();
                digit(
                    mesh,
                    &root,
                    direction,
                    across,
                    [width, depth, length],
                    TOE_PROFILE,
                    true,
                );
                // Top three vertices of the last three rings, in their
                // authored winding. Store only the plate's nine anchors.
                let n = root.len();
                let points = &mesh.positions[start..];
                let top = points[3 * n..4 * n]
                    .iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]))
                    .expect("toe ring")
                    .0;
                toes[i] =
                    std::array::from_fn(|i| points[(2 + i / 3) * n + (top + n + i % 3 - 1) % n]);
            }
        } else {
            join(mesh, &prev, &next);
        }
        prev = next;
    }
    // An inner plantar ring samples the arch and pads rather than
    // stretching every perimeter vertex straight to a single flat fan.
    // All original toe sockets and distal nail anchors remain exact.
    let center_x = sign * LEG[LEG.len() - 1][1] * hip;
    let center_z = 0.045;
    let mut inner = Vec::with_capacity(count);
    for (j, &id) in prev.iter().enumerate() {
        let p = mesh.positions[id as usize];
        let x = center_x + (p[0] - center_x) * 0.55;
        let z = center_z + (p[2] - center_z) * 0.55;
        inner.push(push(
            mesh,
            [x, plantar_height(x, z, sign, hip, mass) * height, z],
            [j as f32 / count as f32, 0.004],
        ));
    }
    join(mesh, &prev, &inner);
    let cap = push(
        mesh,
        [
            center_x,
            plantar_height(center_x, center_z, sign, hip, mass) * height,
            center_z,
        ],
        [0.5, 0.0],
    );
    for j in 0..inner.len() {
        mesh.indices
            .extend([cap, inner[j], inner[(j + 1) % inner.len()]]);
    }
}
fn recalculate_normals(mesh: &mut Mesh, seams: &[(usize, usize)], character: &Character) {
    let height = 1. + 0.10 * morph(character, Morph::Height);
    let shoulder = 1. + 0.13 * morph(character, Morph::ShoulderWidth);
    let leg = 0.08 * morph(character, Morph::LegLength);
    let armpit_y = (1.245 + leg * (1.79 - 1.245) / 0.88) * height;
    // The concave underarm junction has tiny triangles alongside larger
    // arm rings. Area-weighting alone lets the rings dominate the averaged
    // normal and may send a fitted shell through an adjacent skin face.
    // Blend toward equal face-normal contributions in a bounded region.
    // Compute the weights once per vertex, not once per triangle corner.
    let local_weights: Vec<_> = mesh
        .positions
        .iter()
        .map(|p| {
            let wx = (1. - ((p[0].abs() / shoulder - 0.155) / 0.065).abs()).clamp(0., 1.);
            let wy = (1. - ((p[1] - armpit_y) / (0.09 * height)).abs()).clamp(0., 1.);
            let wz = (1. - (p[2] / 0.060).abs()).clamp(0., 1.);
            (2. * wx * wy * wz).clamp(0., 1.)
        })
        .collect();
    let mut local_normals = vec![[0.; 3]; mesh.positions.len()];
    let mut normals = vec![[0.0; 3]; mesh.positions.len()];
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| i as usize);
        let n = cross(
            sub(mesh.positions[b], mesh.positions[a]),
            sub(mesh.positions[c], mesh.positions[a]),
        );
        for i in [a, b, c] {
            normals[i] = add(normals[i], n);
            if local_weights[i] > 0. {
                local_normals[i] = add(local_normals[i], unit(n));
            }
        }
    }
    for &(a, b) in seams {
        let n = add(normals[a], normals[b]);
        normals[a] = n;
        normals[b] = n;
    }
    mesh.normals = normals
        .into_iter()
        .zip(local_normals)
        .zip(local_weights)
        .map(|((n, local), w)| {
            if w == 0. {
                unit(n)
            } else {
                unit(add(
                    unit(n).map(|v| v * (1. - w)),
                    unit(local).map(|v| v * w),
                ))
            }
        })
        .collect();
}
/// Connected full-body topology pilot with shared pelvis and shoulder edges.
/// Hands and feet have individually connected digits.
pub fn standing_body(character: &Character) -> Mesh {
    standing_body_and_digits(character).0
}
pub(crate) struct DigitGuide {
    pub root: [f32; 3],
    pub middle: [f32; 3],
    pub points: Vec<[f32; 3]>,
    pub ring_len: usize,
    pub attachments: Vec<[f32; 3]>,
}
fn record_digit(
    mesh: &Mesh,
    boundary: &[u32],
    direction: [f32; 3],
    length: f32,
    start: usize,
) -> DigitGuide {
    let root = boundary
        .iter()
        .map(|i| mesh.positions[*i as usize])
        .fold([0.; 3], add)
        .map(|v| v / boundary.len() as f32);
    DigitGuide {
        root,
        middle: add(root, direction.map(|v| v * length * 0.46)),
        points: mesh.positions[start..].to_vec(),
        ring_len: boundary.len(),
        attachments: Vec::new(),
    }
}
pub(crate) fn standing_body_and_digits(
    character: &Character,
) -> (Mesh, Vec<DigitGuide>, [[[f32; 3]; 9]; 10]) {
    let mut digits = Vec::with_capacity(10);
    let mut toes = [[[0.; 3]; 9]; 10];
    let mut mesh = bust(character);
    let stride = SIDES + 1;
    let bottom = (mesh.positions.len() - 2) as u32;
    let top = bottom + 1;
    // Remove only the closed bust base, reusing its lower open rim for torso.
    mesh.indices = mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .enumerate()
        .filter(|(i, t)| {
            let side = (i / 2) % SIDES;
            !t.contains(&bottom)
                && !(i / 2 / SIDES < 4 && ((18..30).contains(&side) || (66..78).contains(&side)))
        })
        .flat_map(|(_, t)| t.map(|i| if i == top { bottom } else { i }))
        .collect();
    mesh.positions.swap_remove(bottom as usize);
    mesh.uvs.swap_remove(bottom as usize);
    let mut seams: Vec<_> = (0..RINGS)
        .map(|j| (j * stride, j * stride + SIDES))
        .collect();
    let height = 1.0 + 0.10 * morph(character, Morph::Height);
    let mut upper = 0;
    let mut rows: Vec<_> = (0..=4).rev().map(|r| (r * stride) as u32).collect();
    let depth_morph = morph(character, Morph::ChestDepth);
    for (row, [y, rx, rz, cz]) in TORSO.into_iter().enumerate() {
        let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass) * g(y, 1.0, 0.27);
        let width = mass
            * (1.0
                + 0.20 * morph(character, Morph::WaistWidth) * g(y, 1.11, 0.075)
                + 0.16 * morph(character, Morph::HipWidth) * g(y, 0.91, 0.09));
        // Broad neutral chest, sternum, abdomen and lumbar landmarks.
        // Ring coefficients keep the relief continuous through the torso.
        let sternum_fill = 0.010 * g(y, 1.315, 0.025);
        let chest = 0.012 * g(y, 1.245, 0.070) * mass;
        let sternum = 0.004 * g(y, 1.245, 0.095);
        let abdomen = 0.006 * g(y, 1.035, 0.065) * mass;
        let lumbar = 0.014 * g(y, 1.09, 0.085);
        let shoulder_blade = 0.007 * g(y, 1.245, 0.075);
        let lower = mesh.positions.len() as u32;
        for side in 0..=SIDES {
            let (s, c) = if side == 0 || side == SIDES {
                (0.0, -1.0)
            } else {
                (PI + TAU * side as f32 / SIDES as f32).sin_cos()
            };
            let front = c.max(0.0);
            let back = (-c).max(0.0);
            let detail = chest * front * g(s.abs(), 0.33, 0.24) - sternum * front.powi(8)
                + sternum_fill * front.powi(2)
                + abdomen * front.powi(4)
                + lumbar * back.powi(4)
                - shoulder_blade * back * g(s.abs(), 0.5, 0.22);
            push(
                &mut mesh,
                [rx * width * s, y * height, cz + rz * mass * c + detail],
                [side as f32 / SIDES as f32, y / 1.8],
            );
        }
        join_torso(&mut mesh, lower, upper, row);
        rows.push(lower);
        seams.push((lower as usize, lower as usize + SIDES));
        upper = lower;
    }
    // Two half-ring boundaries share a front-to-back crotch bridge. Opposite
    // winding of the shared bridge closes the pelvis without coincident faces.
    let front = upper + (SIDES / 2) as u32;
    let back = upper;
    let front_z = mesh.positions[front as usize][2];
    let back_z = mesh.positions[back as usize][2];
    let mut bridge = Vec::new();
    for i in 1..8 {
        let t = i as f32 / 8.0;
        bridge.push(push(
            &mut mesh,
            [
                0.0,
                (0.91 - 0.055 * (PI * t).sin()) * height,
                back_z + (front_z - back_z) * t,
            ],
            [0.5, 0.5],
        ));
    }
    let mut left: Vec<_> = (back..=front).rev().collect();
    left.extend(bridge.iter().copied());
    let mut right: Vec<_> = (front..=upper + SIDES as u32).rev().collect();
    right.extend(bridge.into_iter().rev());
    leg(&mut mesh, &left, -1.0, character, &mut toes[..5]);
    leg(&mut mesh, &right, 1.0, character, &mut toes[5..]);
    let mut upper_arm_starts = [0; 2];
    for (i, (lo, sign)) in [(18, -1.0), (66, 1.0)].into_iter().enumerate() {
        let boundary = shoulder_boundary(&rows, lo);
        upper_arm_starts[i] = mesh.positions.len();
        arm(&mut mesh, &boundary, sign, character, &mut digits);
    }
    smooth_shoulder_junctions(&mut mesh, character);
    // The two proximal muscle rings follow the actual relaxed centers.
    // The shoulder socket, elbow and all distal rings stay unchanged.
    let girth = morph(character, Morph::UpperArmGirth);
    if girth != 0. {
        for start in upper_arm_starts {
            for (row, weight) in [(1, 0.55), (2, 0.80)] {
                let ring = &mut mesh.positions[start + 38 * row..start + 38 * (row + 1)];
                let center = ring.iter().copied().fold([0.; 3], add).map(|v| v / 38.);
                for p in ring {
                    *p = add(
                        center,
                        sub(*p, center).map(|v| v * (1. + 0.28 * girth * weight)),
                    );
                }
            }
        }
    }
    // Apply the rib cage control only to torso atlas rings after shoulder
    // junction relaxation so arm sockets and limb vertices stay exact.
    if depth_morph != 0. {
        for (row, [y, _, rz, _]) in TORSO.into_iter().enumerate() {
            let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass) * g(y, 1.0, 0.27);
            for side in 0..=SIDES {
                let c = if side == 0 || side == SIDES {
                    -1.
                } else {
                    (PI + TAU * side as f32 / SIDES as f32).cos()
                };
                let depth = 0.24
                    * depth_morph
                    * CHEST_DEPTH[row]
                    * rz
                    * mass
                    * c
                    * (2. * (c.abs() - 0.5).max(0.)).powi(2);
                mesh.positions[rows[row + 5] as usize + side][2] += depth;
            }
        }
    }
    compact(&mut mesh, &mut seams);
    let delta = 0.08 * morph(character, Morph::LegLength);
    for p in mesh
        .positions
        .iter_mut()
        .chain(digits.iter_mut().flat_map(|d| {
            std::iter::once(&mut d.root)
                .chain(std::iter::once(&mut d.middle))
                .chain(d.points.iter_mut())
        }))
        .chain(toes.iter_mut().flatten())
    {
        let y = p[1] / height;
        let weight = if y <= 0.91 {
            y / 0.91
        } else {
            (1.79 - y).max(0.0) / (1.79 - 0.91)
        };
        p[1] = (y + delta * weight) * height;
    }
    recalculate_normals(&mut mesh, &seams, character);
    (mesh, digits, toes)
}

// Relax only the shoulder root between the rectangular torso socket and
// the first upper-arm rings. Symmetric bounds exclude the neck, hands
// and lower torso. All existing topology and UVs remain unchanged.
fn smooth_shoulder_junctions(mesh: &mut Mesh, character: &Character) {
    let height = 1. + 0.10 * morph(character, Morph::Height);
    let shoulder = 1. + 0.13 * morph(character, Morph::ShoulderWidth);
    let local: Vec<_> = mesh
        .positions
        .iter()
        .map(|p| {
            let x = p[0].abs() / shoulder;
            let y = p[1] / height;
            let wx = (1. - ((x - 0.185) / 0.095).abs()).clamp(0., 1.);
            let wy = (1. - ((y - 1.33) / 0.135).abs()).clamp(0., 1.);
            0.75 * wx * wy
        })
        .collect();
    // One flat stencil list avoids small heap allocations per vertex.
    let mut counts = vec![0u32; mesh.positions.len()];
    let mut stencils = Vec::new();
    for triangle in mesh.indices.as_chunks::<3>().0 {
        for j in 0..3 {
            let i = triangle[j] as usize;
            if local[i] > 0. {
                stencils.push([
                    i,
                    triangle[(j + 1) % 3] as usize,
                    triangle[(j + 2) % 3] as usize,
                ]);
                counts[i] += 2;
            }
        }
    }
    let active: Vec<_> = counts
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, &n)| (i, n as f32))
        .collect();
    let mut sums = vec![[0.; 3]; mesh.positions.len()];
    for _ in 0..4 {
        for &[i, a, b] in &stencils {
            sums[i] = add(add(sums[i], mesh.positions[a]), mesh.positions[b]);
        }
        for &(i, n) in &active {
            let average = sums[i].map(|v| v / n);
            mesh.positions[i] = std::array::from_fn(|j| {
                mesh.positions[i][j] + (average[j] - mesh.positions[i][j]) * local[i]
            });
            sums[i] = [0.; 3];
        }
    }
}
fn shoulder_boundary(rows: &[u32], lo: u32) -> Vec<u32> {
    let hi = lo + 12;
    let mut boundary = Vec::with_capacity(38);
    boundary.extend((lo..=hi).map(|j| rows[7] + j));
    boundary.extend((0..7).rev().map(|r| rows[r] + hi));
    boundary.extend((lo..hi).rev().map(|j| rows[0] + j));
    boundary.extend((1..7).map(|r| rows[r] + lo));
    boundary
}
// Upper arm, elbow, forearm, wrist and palm guide, descending A-pose.
// (centre X, Y, breadth across arm, depth).
const ARM: [[f32; 4]; 11] = [
    [0.193, 1.309, 0.052, 0.048],
    [0.218, 1.249, 0.047, 0.043],
    [0.239, 1.169, 0.039, 0.038],
    [0.258, 1.095, 0.033, 0.031],
    [0.273, 1.050, 0.031, 0.029],
    [0.292, 1.003, 0.032, 0.028],
    [0.313, 0.951, 0.022, 0.021],
    [0.326, 0.915, 0.020, 0.019],
    [0.335, 0.890, 0.027, 0.017],
    [0.342, 0.872, 0.032, 0.018],
    [0.356, 0.828, 0.035, 0.012],
];
// Original depth relief (metres): anterior muscle/crease and posterior
// muscle/olecranon. Values taper to zero before the fixed hand atlas.
const ARM_RELIEF: [[f32; 2]; 11] = [
    [0.002, 0.001],
    [0.005, 0.003],
    [0.006, 0.004],
    [-0.004, 0.004],
    [0.005, 0.003],
    [0.003, 0.002],
    [0.001, 0.001],
    [0., 0.],
    [0., 0.],
    [0., 0.],
    [0., 0.],
];
// Extend the centerline from shoulder to wrist; the hand and fingers
// translate together with the wrist instead of being stretched.
pub(crate) fn arm_length_offset(y: f32, amount: f32) -> [f32; 2] {
    let delta = 0.16 * amount * (1.309 - y).clamp(0., 0.394);
    [0.337 * delta, -delta]
}
fn arm(
    mesh: &mut Mesh,
    boundary: &[u32],
    sign: f32,
    character: &Character,
    digits: &mut Vec<DigitGuide>,
) {
    let height = 1.0 + 0.1 * morph(character, Morph::Height);
    let shoulder = 1.0 + 0.13 * morph(character, Morph::ShoulderWidth);
    let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass);
    let mid = boundary
        .iter()
        .map(|i| mesh.positions[*i as usize])
        .fold([0.0; 3], add)
        .map(|v| v / boundary.len() as f32);
    let plane: Vec<_> = boundary
        .iter()
        .map(|i| {
            let p = sub(mesh.positions[*i as usize], mid);
            [sign * 0.93 * p[0] + 0.37 * p[1], p[2]]
        })
        .collect();
    let signed_area: f32 = plane
        .iter()
        .zip(plane.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum();
    let start = plane[0][1].atan2(plane[0][0]);
    let mut previous = boundary.to_vec();
    let length = morph(character, Morph::ArmLength);
    for (row, [cx, y, rx, rz]) in ARM.into_iter().enumerate() {
        let [dx, dy] = arm_length_offset(y, length);
        let mut next = Vec::with_capacity(boundary.len());
        for i in 0..boundary.len() {
            // Align the palm to a fixed, mirrored index atlas; only the
            // proximal ring orientation depends on shoulder morphology.
            let blend = ((row as f32 - 5.) / 2.).clamp(0., 1.);
            let phase = start + blend * (sign * TAU * 15. / 38. - start);
            let angle = phase + signed_area.signum() * TAU * i as f32 / boundary.len() as f32;
            let (s, c) = angle.sin_cos();
            let [front, back] = ARM_RELIEF[row];
            let mut depth =
                rz * mass * s + mass * (front * s.max(0.).powi(2) - back * s.min(0.).powi(2));
            // Shallow thenar and hypothenar pads on the palmar side of
            // the two intermediate hand rings. Keep the thumb socket,
            // wrist and distal finger roots fixed, including their UVs.
            if (8..=9).contains(&row) && !(2..=6).contains(&i) {
                let taper = [0.75, 1.0][row - 8];
                depth += mass
                    * taper
                    * 0.0032
                    * s.max(0.).powi(2)
                    * (g(c, -0.48, 0.22) + 0.85 * g(c, 0.48, 0.22));
            }
            next.push(push(
                mesh,
                [
                    sign * ((cx + dx) * shoulder + 0.93 * rx * mass * c),
                    (y + dy) * height + 0.37 * rx * mass * c,
                    depth,
                ],
                [i as f32 / boundary.len() as f32, y / 1.8],
            ));
        }
        if row == 9 {
            // Leave a four-edge socket on the medial palm for the thumb.
            // The new boundary follows precisely the removed quad winding.
            for j in 0..previous.len() {
                if (2..6).contains(&j) {
                    continue;
                }
                let k = (j + 1) % previous.len();
                let [a, b, c, d] = [previous[j], previous[k], next[j], next[k]];
                mesh.indices.extend([a, b, c, b, d, c]);
            }
            let mut socket = previous[2..=6].to_vec();
            socket.extend(next[2..=6].iter().rev().copied());
            let direction = unit([-sign * 0.60, -0.73, 0.32]);
            let start = mesh.positions.len();
            digit(
                mesh,
                &socket,
                direction,
                unit(cross(direction, [0., 0., 1.])),
                [0.0115 * mass, 0.0115 * mass, 0.057 * mass],
                FINGER_PROFILE,
                false,
            );
            digits.push(record_digit(mesh, &socket, direction, 0.057 * mass, start));
        } else {
            join(mesh, &previous, &next);
        }
        previous = next;
    }
    previous.rotate_left(23);
    // Four finger sockets share three front-to-back interdigital web edges.
    // The alternating loop orientation closes each shared web exactly once.
    let subdivisions = [0, 6, 10, 13, 19];
    let mut bridges: Vec<Vec<u32>> = Vec::new();
    for j in subdivisions {
        let a = previous[j];
        let b = previous[(38 - j) % 38];
        if a == b {
            bridges.push(vec![a]);
        } else {
            let front = mesh.positions[a as usize];
            let back = mesh.positions[b as usize];
            bridges.push(vec![
                a,
                push(
                    mesh,
                    std::array::from_fn(|k| (front[k] + back[k]) * 0.5),
                    [0.5, 0.46],
                ),
                b,
            ]);
        }
    }
    let breadth = [sign * 0.93, 0.37, 0.];
    let down = [sign * 0.37, -0.93, 0.];
    for (i, (length, spread)) in [
        (0.068, 0.11),
        (0.081, 0.035),
        (0.084, -0.035),
        (0.074, -0.09),
    ]
    .into_iter()
    .enumerate()
    {
        let lo = subdivisions[i];
        let hi = subdivisions[i + 1];
        let mut root = previous[lo..=hi].to_vec();
        root.extend(bridges[i + 1].iter().skip(1).copied());
        root.extend(((lo + 1)..hi).rev().map(|j| previous[38 - j]));
        root.extend(bridges[i].iter().rev().take(bridges[i].len() - 1).copied());
        let direction = unit(add(down, breadth.map(|x| x * spread)));
        let across = unit(cross(direction, [0., 0., 1.]));
        let across = across.map(|x| x * sign);
        let start = mesh.positions.len();
        digit(
            mesh,
            &root,
            direction,
            across,
            [
                [0.0095, 0.0074, 0.0069, 0.0095][i] * mass,
                0.010 * mass,
                length * mass,
            ],
            FINGER_PROFILE,
            false,
        );
        digits.push(record_digit(mesh, &root, direction, length * mass, start));
    }
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}
// Preserve the hand atlas exactly; toes are shorter and retain a
// broader terminal pad rather than tapering like a fingertip.
const FINGER_PROFILE: [f32; 5] = [1.0, 0.87, 0.92, 0.76, 0.53];
const TOE_PROFILE: [f32; 5] = [1.0, 0.94, 0.96, 0.90, 0.86];
/// Connect an anatomical socket to successively tapered phalanx profiles.
fn digit(
    mesh: &mut Mesh,
    boundary: &[u32],
    direction: [f32; 3],
    across: [f32; 3],
    [width, depth, length]: [f32; 3],
    profile: [f32; 5],
    round_toe: bool,
) {
    let other = unit(cross(direction, across));
    let center = boundary
        .iter()
        .map(|i| mesh.positions[*i as usize])
        .fold([0.; 3], add)
        .map(|v| v / boundary.len() as f32);
    let angles: Vec<_> = boundary
        .iter()
        .map(|i| {
            let p = sub(mesh.positions[*i as usize], center);
            dot(p, other).atan2(dot(p, across))
        })
        .collect();
    // Toe socket top/bottom samples are crowded near the vertical axis.
    // Gradually regularize their angular spacing toward the distal pad,
    // preserving the socket order and the original unchanged finger path.
    let winding = if round_toe {
        angles
            .iter()
            .zip(angles.iter().cycle().skip(1))
            .map(|(a, b)| (b - a).sin())
            .sum::<f32>()
            .signum()
    } else {
        0.
    };
    let mut prev = boundary.to_vec();
    for (distance, scale) in [0.23, 0.46, 0.61, 0.82, 0.94].into_iter().zip(profile) {
        let midpoint = add(center, direction.map(|v| v * length * distance));
        let next: Vec<_> = angles
            .iter()
            .enumerate()
            .map(|(j, a)| {
                let angle = if round_toe {
                    let desired = angles[0] + winding * TAU * j as f32 / angles.len() as f32;
                    let delta = (desired - a + PI).rem_euclid(TAU) - PI;
                    a + (distance * 2.0).min(1.0) * delta
                } else {
                    *a
                };
                let (s, c) = angle.sin_cos();
                let p = add(
                    midpoint,
                    add(
                        across.map(|v| v * width * scale * c),
                        other.map(|v| v * depth * scale * s),
                    ),
                );
                push(mesh, p, [j as f32 / angles.len() as f32, 0.43])
            })
            .collect();
        join(mesh, &prev, &next);
        prev = next;
    }
    let tip = push(
        mesh,
        add(center, direction.map(|v| v * length)),
        [0.5, 0.42],
    );
    for j in 0..prev.len() {
        mesh.indices
            .extend([tip, prev[j], prev[(j + 1) % prev.len()]]);
    }
}

fn compact(mesh: &mut Mesh, seams: &mut [(usize, usize)]) {
    // Removing shoulder holes leaves interior grid vertices unused. Compact
    // the surface and remap seams before normals; no dangling vertices.
    let mut used = vec![false; mesh.positions.len()];
    for &i in &mesh.indices {
        used[i as usize] = true;
    }
    let mut remap = vec![0; used.len()];
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for (i, keep) in used.into_iter().enumerate() {
        if keep {
            remap[i] = positions.len();
            positions.push(mesh.positions[i]);
            uvs.push(mesh.uvs[i]);
        }
    }
    for i in &mut mesh.indices {
        *i = remap[*i as usize] as u32;
    }
    for (a, b) in seams {
        *a = remap[*a];
        *b = remap[*b];
    }
    mesh.positions = positions;
    mesh.uvs = uvs;
}
