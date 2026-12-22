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
    [0.055, 0.102, 0.041, 0.100, 0.059],
    [0.020, 0.102, 0.040, 0.112, 0.066],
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
fn leg(mesh: &mut Mesh, boundary: &[u32], sign: f32, character: &Character) {
    let hip = 1.0 + 0.16 * morph(character, Morph::HipWidth);
    let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass);
    let height = 1.0 + 0.10 * morph(character, Morph::Height);
    let center_x = sign * 0.086 * hip;
    let angles: Vec<_> = boundary
        .iter()
        .map(|i| {
            let p = mesh.positions[*i as usize];
            (p[2] + 0.007).atan2(p[0] - center_x)
        })
        .collect();
    let mut prev = boundary.to_vec();
    for [y, cx, rx, rz, cz] in LEG {
        let mut next = Vec::with_capacity(angles.len());
        for (j, a) in angles.iter().enumerate() {
            let (s, c) = a.sin_cos();
            next.push(push(
                mesh,
                [
                    sign * cx * hip + rx * mass * hip * c,
                    y * height,
                    cz + rz * mass * s,
                ],
                [j as f32 / angles.len() as f32, y / 1.8],
            ));
        }
        join(mesh, &prev, &next);
        prev = next;
    }
    let cap = push(
        mesh,
        [sign * LEG[LEG.len() - 1][1] * hip, 0.020 * height, 0.045],
        [0.5, 0.0],
    );
    for j in 0..prev.len() {
        mesh.indices
            .extend([cap, prev[j], prev[(j + 1) % prev.len()]]);
    }
}
fn recalculate_normals(mesh: &mut Mesh, seams: &[(usize, usize)]) {
    let mut normals = vec![[0.0; 3]; mesh.positions.len()];
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| i as usize);
        let n = cross(
            sub(mesh.positions[b], mesh.positions[a]),
            sub(mesh.positions[c], mesh.positions[a]),
        );
        for i in [a, b, c] {
            normals[i] = add(normals[i], n);
        }
    }
    for &(a, b) in seams {
        let n = add(normals[a], normals[b]);
        normals[a] = n;
        normals[b] = n;
    }
    mesh.normals = normals.into_iter().map(unit).collect();
}
/// Connected full-body topology pilot with shared pelvis and shoulder edges.
/// Hands and feet are simple closed forms, not detailed digit anatomy.
pub fn standing_body(character: &Character) -> Mesh {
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
    for (row, [y, rx, rz, cz]) in TORSO.into_iter().enumerate() {
        let mass = 1.0 + 0.12 * morph(character, Morph::BodyMass) * g(y, 1.0, 0.27);
        let width = mass
            * (1.0
                + 0.20 * morph(character, Morph::WaistWidth) * g(y, 1.11, 0.075)
                + 0.16 * morph(character, Morph::HipWidth) * g(y, 0.91, 0.09));
        let lower = mesh.positions.len() as u32;
        for side in 0..=SIDES {
            let (s, c) = if side == 0 || side == SIDES {
                (0.0, -1.0)
            } else {
                (PI + TAU * side as f32 / SIDES as f32).sin_cos()
            };
            push(
                &mut mesh,
                [rx * width * s, y * height, cz + rz * mass * c],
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
    leg(&mut mesh, &left, -1.0, character);
    leg(&mut mesh, &right, 1.0, character);
    for (lo, sign) in [(18, -1.0), (66, 1.0)] {
        let boundary = shoulder_boundary(&rows, lo);
        arm(&mut mesh, &boundary, sign, character);
    }
    compact(&mut mesh, &mut seams);
    let delta = 0.08 * morph(character, Morph::LegLength);
    for p in &mut mesh.positions {
        let y = p[1] / height;
        let weight = if y <= 0.91 {
            y / 0.91
        } else {
            (1.79 - y).max(0.0) / (1.79 - 0.91)
        };
        p[1] = (y + delta * weight) * height;
    }
    recalculate_normals(&mut mesh, &seams);
    mesh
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
// Upper arm, elbow, forearm, wrist, and closed palm guide, descending A-pose.
// (centre X, Y, breadth across arm, depth). Digits not yet separated.
const ARM: [[f32; 4]; 10] = [
    [0.193, 1.309, 0.052, 0.048],
    [0.218, 1.249, 0.047, 0.043],
    [0.239, 1.169, 0.039, 0.038],
    [0.258, 1.095, 0.033, 0.031],
    [0.273, 1.050, 0.031, 0.029],
    [0.292, 1.003, 0.032, 0.028],
    [0.313, 0.951, 0.022, 0.021],
    [0.326, 0.915, 0.020, 0.019],
    [0.342, 0.872, 0.029, 0.020],
    [0.356, 0.828, 0.022, 0.014],
];
fn arm(mesh: &mut Mesh, boundary: &[u32], sign: f32, character: &Character) {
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
    for [cx, y, rx, rz] in ARM {
        let mut next = Vec::with_capacity(boundary.len());
        for i in 0..boundary.len() {
            let angle = start + signed_area.signum() * TAU * i as f32 / boundary.len() as f32;
            let (s, c) = angle.sin_cos();
            next.push(push(
                mesh,
                [
                    sign * (cx * shoulder + 0.93 * rx * mass * c),
                    y * height + 0.37 * rx * mass * c,
                    rz * mass * s,
                ],
                [i as f32 / boundary.len() as f32, y / 1.8],
            ));
        }
        join(mesh, &previous, &next);
        previous = next;
    }
    let cap = push(
        mesh,
        [sign * 0.362 * shoulder, 0.81 * height, 0.0],
        [0.5, 0.45],
    );
    for j in 0..previous.len() {
        mesh.indices
            .extend([cap, previous[j], previous[(j + 1) % previous.len()]]);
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
