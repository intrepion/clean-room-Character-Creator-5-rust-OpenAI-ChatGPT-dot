//! Original sculpted scalp shells with asymmetric hairlines and subtle
//! directional relief. This is fixed geometry, not simulated individual hair.
use crate::outfit::reference_body;
use crate::{Material, Mesh, Part, add, cross, g, sub, unit};
use formwright_engine::{Appearance, Character};

#[derive(Clone, Copy)]
struct Style {
    front: f32,
    back: f32,
    volume: f32,
    flow: f32,
    color: [f32; 3],
}
const STYLES: [Style; 4] = [
    Style {
        front: 1.703,
        back: 1.625,
        volume: 0.012,
        flow: 0.5,
        color: [0.025, 0.019, 0.015],
    },
    Style {
        front: 1.703,
        back: 1.600,
        volume: 0.022,
        flow: -0.9,
        color: [0.16, 0.073, 0.035],
    },
    Style {
        front: 1.695,
        back: 1.582,
        volume: 0.021,
        flow: 0.9,
        color: [0.28, 0.083, 0.033],
    },
    Style {
        front: 1.720,
        back: 1.635,
        volume: 0.008,
        flow: -0.3,
        color: [0.47, 0.43, 0.37],
    },
];
fn hairline(style: Style, [x, _, z]: [f32; 3]) -> f32 {
    let front = (z / (x.abs() + z.abs() + 0.01)).clamp(-1., 1.);
    let temple = 0.009 * (1. - front.abs());
    style.back
        + (style.front - style.back) * (front + 1.) * 0.5
        + temple
        + 0.006 * style.flow * x / 0.09
}
fn clearance(style: Style, p: [f32; 3]) -> f32 {
    let [x, y, z] = p;
    let rim = ((y - hairline(style, p)) / 0.045).clamp(0., 1.);
    let crown = g(y, 1.754, 0.064);
    let flow = (x * 110. + z * 75. * style.flow + (y - 1.7) * 40.).sin();
    0.0025 + rim * style.volume * crown * (0.80 + 0.20 * flow)
}
pub(crate) fn hair_part(body: &Mesh, character: &Character) -> Part {
    let reference = reference_body();
    assert_eq!(body.indices, reference.indices);
    let style = STYLES[character.appearance(Appearance::Hair) as usize];
    let mut mesh = Mesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    let mut map = vec![u32::MAX; body.positions.len()];
    for t in body.indices.as_chunks::<3>().0 {
        if !t.iter().all(|&i| {
            let p = reference.positions[i as usize];
            p[1] >= hairline(style, p)
        }) {
            continue;
        }
        for &index in t {
            let i = index as usize;
            if map[i] == u32::MAX {
                map[i] = mesh.positions.len() as u32;
                let p = body.positions[i];
                let n = body.normals[i];
                let h = clearance(style, reference.positions[i]);
                mesh.positions
                    .push(std::array::from_fn(|j| p[j] + n[j] * h));
                mesh.normals.push([0.; 3]);
                mesh.uvs.push(body.uvs[i]);
            }
            mesh.indices.push(map[i]);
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
    Part {
        mesh,
        material: Material {
            name: "Original sculpted hair",
            color: style.color,
            roughness: 0.68,
        },
    }
}
