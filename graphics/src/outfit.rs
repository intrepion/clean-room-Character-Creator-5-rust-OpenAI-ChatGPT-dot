//! Authored fitted garment panels over the continuous deformed control cage.
//! The topology is inherited from the body, with positive normal clearance.
//! Not simulated cloth: draping, wrinkles, thickness at hems and rigging remain.
use crate::{Material, Mesh, Part, standing_body, unit};
use formwright_engine::{Appearance, Character};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Outfit {
    collar: f32,
    sleeveless: bool,
    sleeve: f32,
    pants_hem: f32,
    top: [f32; 3],
    pants: [f32; 3],
}
// Original three palettes/cuts: jersey/trouser, long sleeve/trouser, tank/shorts.
// Linear RGB. Shape boundaries use neutral anatomical metres, not pixel paths.
const OUTFITS: [Outfit; 3] = [
    Outfit {
        collar: 1.415,
        sleeveless: false,
        sleeve: 1.135,
        pants_hem: 0.095,
        top: [0.035, 0.22, 0.24],
        pants: [0.045, 0.055, 0.085],
    },
    Outfit {
        collar: 1.44,
        sleeveless: false,
        sleeve: 0.93,
        pants_hem: 0.095,
        top: [0.26, 0.065, 0.045],
        pants: [0.12, 0.105, 0.07],
    },
    Outfit {
        collar: 1.395,
        sleeveless: true,
        sleeve: 1.34,
        pants_hem: 0.50,
        top: [0.46, 0.38, 0.28],
        pants: [0.05, 0.12, 0.17],
    },
];

// Muted original studio palette; zero uses the chosen garment's own
// material color. The same independent choices work for any cut.
const CLOTH_COLORS: [[f32; 3]; 6] = [
    [0.040, 0.045, 0.055], // charcoal
    [0.64, 0.60, 0.52],    // ivory
    [0.075, 0.17, 0.09],   // moss
    [0.31, 0.10, 0.055],   // rust
    [0.045, 0.10, 0.24],   // cobalt
    [0.40, 0.28, 0.16],    // sand
];
fn cloth_color(auto: [f32; 3], selection: u8) -> [f32; 3] {
    if selection == 0 {
        auto
    } else {
        CLOTH_COLORS[selection as usize - 1]
    }
}

type Cuts = BTreeMap<(u32, u32), Vec<f32>>;

// Original matte fabric detail on the neutral atlas. A folded edge
// darkens at every clipped collar, cuff and hem. The restrained side
// seam follows the lateral surface; neither pattern follows pose-space
// lighting or changes with the current body proportions.
fn fabric_tint([x, _, z]: [f32; 3], edge_distance: f32) -> [u8; 4] {
    let t = (edge_distance / 0.022).clamp(0., 1.);
    let interior = t * t * (3. - 2. * t);
    let lateral = ((x.abs() - 0.06) / 0.04).clamp(0., 1.);
    let seam = (1. - z.abs() / 0.014).clamp(0., 1.);
    let value = ((0.77 + 0.23 * interior - 0.055 * interior * lateral * seam) * 255.).round() as u8;
    [value, value, value, 255]
}

fn panel_mesh(
    body: &Mesh,
    reference: &Mesh,
    clearance: f32,
    select: impl Fn([f32; 3]) -> bool,
    distance: impl Fn([f32; 3]) -> f32,
) -> (Mesh, Cuts, Vec<[u8; 4]>) {
    assert_eq!(body.positions.len(), reference.positions.len());
    assert_eq!(body.indices, reference.indices);
    let mut mesh = Mesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    let mut tints = Vec::new();
    let mut mapped = vec![u32::MAX; body.positions.len()];
    let distances: Vec<_> = reference.positions.iter().copied().map(distance).collect();
    let mut edges = BTreeMap::<(u32, u32), u32>::new();
    let mut cuts = Cuts::new();
    for triangle in body.indices.as_chunks::<3>().0 {
        if !triangle
            .iter()
            .all(|&i| select(reference.positions[i as usize]))
        {
            continue;
        }
        let mut polygon = [0u32; 4];
        let mut count = 0usize;
        for j in 0..3 {
            let a = triangle[j];
            let b = triangle[(j + 1) % 3];
            let da = distances[a as usize];
            let db = distances[b as usize];
            if da >= 0. {
                let i = a as usize;
                if mapped[i] == u32::MAX {
                    mapped[i] = mesh.positions.len() as u32;
                    let p = body.positions[i];
                    let n = body.normals[i];
                    mesh.positions
                        .push(std::array::from_fn(|j| p[j] + n[j] * clearance));
                    mesh.normals.push(n);
                    mesh.uvs.push(body.uvs[i]);
                    tints.push(fabric_tint(reference.positions[i], da));
                }
                polygon[count] = mapped[i];
                count += 1;
            }
            if (da >= 0.) != (db >= 0.) {
                let (a, b) = (a.min(b), a.max(b));
                polygon[count] = *edges.entry((a, b)).or_insert_with(|| {
                    let (a, b) = (a as usize, b as usize);
                    let t = (distances[a] / (distances[a] - distances[b])).clamp(0.0001, 0.9999);
                    let pa = body.positions[a];
                    let pb = body.positions[b];
                    let na = body.normals[a];
                    let nb = body.normals[b];
                    let n = unit(std::array::from_fn(|j| na[j] + (nb[j] - na[j]) * t));
                    let p =
                        std::array::from_fn(|j| (pa[j] + (pb[j] - pa[j]) * t) + n[j] * clearance);
                    cuts.entry((a as u32, b as u32)).or_default().push(t);
                    let uv = std::array::from_fn(|j| {
                        body.uvs[a][j] + (body.uvs[b][j] - body.uvs[a][j]) * t
                    });
                    let id = mesh.positions.len() as u32;
                    mesh.positions.push(p);
                    mesh.normals.push(n);
                    mesh.uvs.push(uv);
                    let [ra, rb] = [reference.positions[a], reference.positions[b]];
                    let bind = std::array::from_fn(|j| ra[j] + (rb[j] - ra[j]) * t);
                    tints.push(fabric_tint(bind, 0.));
                    id
                });
                count += 1;
            }
        }
        for j in 1..count.saturating_sub(1) {
            mesh.indices
                .extend([polygon[0], polygon[j], polygon[j + 1]]);
        }
    }
    (mesh, cuts, tints)
}

/// Shared neutral atlas for fitted surfaces; editing never rebuilds a second body.
pub(crate) fn reference_body() -> &'static Mesh {
    static REFERENCE: OnceLock<Mesh> = OnceLock::new();
    REFERENCE.get_or_init(|| standing_body(&Character::default()))
}
pub(crate) fn outfit_parts(body: &Mesh, character: &Character) -> ([Part; 2], Mesh) {
    let reference = reference_body();
    let outfit = OUTFITS[character.appearance(Appearance::Outfit) as usize];
    let (top, mut cuts, top_tints) = panel_mesh(
        body,
        reference,
        0.008,
        |[_, y, _]| (0.78..=1.62).contains(&y),
        |[x, y, z]| {
            // A shallow crew neckline wraps up over both shoulders and
            // dips at the front, rather than cutting the body horizontally.
            let lateral = ((x.abs() - 0.035) / 0.075).clamp(0., 1.);
            let shoulder = lateral * lateral * (3. - 2. * lateral);
            let forward = (z / 0.065).clamp(0., 1.);
            let collar = outfit.collar + 0.040 * shoulder - 0.015 * (1. - shoulder) * forward;
            if outfit.sleeveless {
                // Smooth mirrored side opening, narrower around the arm root
                // and shoulder, broader around the torso below the armpit.
                let armhole = 0.182 - 0.048 * crate::g(y, 1.30, 0.075);
                return (collar - y).min(y - 1.02).min(armhole - x.abs());
            }
            let span = ((x.abs() - 0.155) / 0.05).clamp(0., 1.);
            let transition = span * span * (3. - 2. * span);
            let hem = 1.02 + (outfit.sleeve - 1.02) * transition;
            (collar - y).min(y - hem)
        },
    );
    let (pants, pants_cuts, pants_tints) = panel_mesh(
        body,
        reference,
        0.004,
        |[x, y, _]| x.abs() <= 0.3 && y <= 1.15,
        |[x, y, _]| (0.18 - x.abs()).min(1.065 - y).min(y - outfit.pants_hem),
    );
    for (edge, ts) in pants_cuts {
        cuts.entry(edge).or_default().extend(ts);
    }
    let skin = subdivide_edges(body, cuts);
    (
        [
            Part {
                tints: Some(top_tints),
                mesh: top,
                material: Material {
                    name: "Fitted top",
                    color: cloth_color(outfit.top, character.appearance(Appearance::TopColor)),
                    roughness: 0.9,
                },
            },
            Part {
                tints: Some(pants_tints),
                mesh: pants,
                material: Material {
                    name: "Fitted bottoms",
                    color: cloth_color(outfit.pants, character.appearance(Appearance::BottomColor)),
                    roughness: 0.92,
                },
            },
        ],
        skin,
    )
}

// Each new garment boundary has a corresponding actual skin vertex. Both
// move through the same rig weights. Split only incident triangles, retaining
// the base cage for outfit selection. Split each existing boundary edge
// into a fan from the opposite corner, avoiding inserted interior vertices
// whose nonlinear skin weights can fold across a posed sleeve cut.
fn subdivide_edges(body: &Mesh, cuts: Cuts) -> Mesh {
    let mut skin = Mesh {
        positions: body.positions.clone(),
        normals: body.normals.clone(),
        uvs: body.uvs.clone(),
        indices: Vec::with_capacity(body.indices.len()),
    };
    let mut touched = vec![false; body.positions.len()];
    let mut edge_ids = BTreeMap::new();
    for ((a, b), mut ts) in cuts {
        touched[a as usize] = true;
        touched[b as usize] = true;
        ts.sort_by(f32::total_cmp);
        ts.dedup();
        let ids = ts
            .into_iter()
            .map(|t| {
                let (a, b) = (a as usize, b as usize);
                let p = std::array::from_fn(|j| {
                    body.positions[a][j] + (body.positions[b][j] - body.positions[a][j]) * t
                });
                let n = unit(std::array::from_fn(|j| {
                    body.normals[a][j] + (body.normals[b][j] - body.normals[a][j]) * t
                }));
                let uv =
                    std::array::from_fn(|j| body.uvs[a][j] + (body.uvs[b][j] - body.uvs[a][j]) * t);
                let id = skin.positions.len() as u32;
                skin.positions.push(p);
                skin.normals.push(n);
                skin.uvs.push(uv);
                id
            })
            .collect::<Vec<_>>();
        edge_ids.insert((a, b), ids);
    }
    let mut local = Vec::with_capacity(9);
    let mut edge = Vec::with_capacity(9);
    for t in body.indices.as_chunks::<3>().0 {
        if !t.iter().any(|&id| touched[id as usize]) {
            skin.indices.extend_from_slice(t);
            continue;
        }
        local.clear();
        local.push(*t);
        for i in 0..3 {
            let a = t[i];
            let b = t[(i + 1) % 3];
            if !touched[a as usize] || !touched[b as usize] {
                continue;
            }
            let Some(ids) = edge_ids.get(&(a.min(b), a.max(b))) else {
                continue;
            };
            let owner = local
                .iter()
                .position(|t| t.contains(&a) && t.contains(&b))
                .expect("boundary edge");
            let count_before = local.len();
            let old = local.swap_remove(owner);
            // Preserve precisely the original directed boundary winding.
            let from = old.iter().position(|&v| v == a).expect("edge start");
            debug_assert_eq!(old[(from + 1) % 3], b);
            let opposite = old[(from + 2) % 3];
            edge.clear();
            edge.push(a);
            if a < b {
                edge.extend(ids.iter().copied());
            } else {
                edge.extend(ids.iter().rev().copied());
            }
            edge.push(b);
            for pair in edge.windows(2) {
                local.push([pair[0], pair[1], opposite]);
            }
            debug_assert_eq!(local.len(), count_before + ids.len());
        }
        for triangle in &local {
            skin.indices.extend_from_slice(triangle);
        }
    }
    skin
}

#[cfg(test)]
mod split_tests {
    use super::*;

    #[test]
    fn paired_triangle_split_preserves_winding_area_and_shared_edge() {
        let body = Mesh {
            positions: vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
            normals: vec![[0., 0., 1.]; 4],
            uvs: vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        // Include multiple cuts on the shared diagonal, with unsorted and
        // duplicate entries as may arise from different garment panels.
        let cuts = Cuts::from([
            ((0, 1), vec![0.25, 0.75]),
            ((0, 2), vec![0.75, 0.25, 0.25]),
            ((1, 2), vec![0.5]),
            ((2, 3), vec![0.5]),
            ((0, 3), vec![0.5]),
        ]);
        let skin = subdivide_edges(&body, cuts);
        assert_eq!(skin.positions.len(), 11);
        assert_eq!(skin.indices.len() / 3, 11);
        assert_eq!(&skin.positions[..4], &body.positions);
        assert_eq!(&skin.uvs[..4], &body.uvs);
        let mut area = 0.;
        let mut incidence = BTreeMap::<(u32, u32), (usize, i32)>::new();
        let mut used = vec![false; skin.positions.len()];
        for t in skin.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| skin.positions[i as usize]);
            let twice = crate::cross(crate::sub(b, a), crate::sub(c, a))[2];
            assert!(twice > 0.);
            area += twice * 0.5;
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                used[a as usize] = true;
                let entry = incidence.entry((a.min(b), a.max(b))).or_default();
                entry.0 += 1;
                entry.1 += if a < b { 1 } else { -1 };
            }
        }
        assert_eq!(area, 1.);
        assert!(used.iter().all(|&v| v));
        for &(count, direction) in incidence.values() {
            // A boundary edge has one signed incident face; an interior
            // edge has two oppositely oriented incident faces.
            assert_eq!(count + direction.unsigned_abs() as usize, 2);
        }
        for pair in [[0, 6], [6, 7], [7, 2]] {
            let [a, b] = pair;
            assert_eq!(incidence[&(a.min(b), a.max(b))], (2, 0));
        }
    }
}
