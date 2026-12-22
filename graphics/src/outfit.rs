//! Authored fitted garment panels over the continuous deformed control cage.
//! The topology is inherited from the body, with positive normal clearance.
//! Not simulated cloth: draping, wrinkles, thickness at hems and rigging remain.
use crate::{Material, Mesh, Part, standing_body};
use formwright_engine::{Appearance, Character};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Outfit {
    collar: f32,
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
        sleeve: 1.135,
        pants_hem: 0.095,
        top: [0.035, 0.22, 0.24],
        pants: [0.045, 0.055, 0.085],
    },
    Outfit {
        collar: 1.44,
        sleeve: 0.93,
        pants_hem: 0.095,
        top: [0.26, 0.065, 0.045],
        pants: [0.12, 0.105, 0.07],
    },
    Outfit {
        collar: 1.395,
        sleeve: 1.34,
        pants_hem: 0.50,
        top: [0.46, 0.38, 0.28],
        pants: [0.05, 0.12, 0.17],
    },
];

fn panel_mesh(
    body: &Mesh,
    reference: &Mesh,
    clearance: f32,
    select: impl Fn([f32; 3]) -> bool,
) -> Mesh {
    assert_eq!(body.positions.len(), reference.positions.len());
    assert_eq!(body.indices, reference.indices);
    let mut mesh = Mesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    let mut mapped = vec![u32::MAX; body.positions.len()];
    for triangle in body.indices.as_chunks::<3>().0 {
        if !triangle
            .iter()
            .all(|&i| select(reference.positions[i as usize]))
        {
            continue;
        }
        for &index in triangle {
            let i = index as usize;
            if mapped[i] == u32::MAX {
                mapped[i] = mesh.positions.len() as u32;
                let p = body.positions[i];
                let n = body.normals[i];
                mesh.positions
                    .push(std::array::from_fn(|j| p[j] + n[j] * clearance));
                mesh.normals.push(n);
                mesh.uvs.push(body.uvs[i]);
            }
            mesh.indices.push(mapped[i]);
        }
    }
    mesh
}

/// Shared neutral atlas for fitted surfaces; editing never rebuilds a second body.
pub(crate) fn reference_body() -> &'static Mesh {
    static REFERENCE: OnceLock<Mesh> = OnceLock::new();
    REFERENCE.get_or_init(|| standing_body(&Character::default()))
}
pub(crate) fn outfit_parts(body: &Mesh, character: &Character) -> [Part; 2] {
    let reference = reference_body();
    let outfit = OUTFITS[character.appearance(Appearance::Outfit) as usize];
    let top = panel_mesh(body, reference, 0.008, |[x, y, _]| {
        y <= outfit.collar
            && if x.abs() <= 0.18 {
                y >= 1.02
            } else {
                y >= outfit.sleeve
            }
    });
    let pants = panel_mesh(body, reference, 0.004, |[x, y, _]| {
        x.abs() <= 0.18 && y <= 1.065 && y >= outfit.pants_hem
    });
    [
        Part {
            tints: None,
            mesh: top,
            material: Material {
                name: "Fitted top",
                color: outfit.top,
                roughness: 0.9,
            },
        },
        Part {
            tints: None,
            mesh: pants,
            material: Material {
                name: "Fitted bottoms",
                color: outfit.pants,
                roughness: 0.92,
            },
        },
    ]
}
