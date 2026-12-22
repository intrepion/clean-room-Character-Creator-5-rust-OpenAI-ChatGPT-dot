mod common;
use formwright_engine::{Appearance, Command, Editor, Morph};
use formwright_geometry::{Part, character_glb, character_scene};
fn part<'a>(parts: &'a [Part], name: &str) -> &'a Part {
    parts
        .iter()
        .find(|p| p.material.name == name)
        .expect("original garment part")
}
#[test]
fn every_outfit_has_original_fitted_upper_and_lower_meshes() {
    let mut editor = Editor::default();
    let mut colors = Vec::new();
    let mut counts = Vec::new();
    for outfit in 0..Appearance::Outfit.count() {
        editor
            .apply(Command::SetAppearance(Appearance::Outfit, outfit))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let top = part(&scene.parts, "Fitted top");
        let lower = part(&scene.parts, "Fitted bottoms");
        colors.push([top.material.color, lower.material.color]);
        counts.push([top.mesh.indices.len(), lower.mesh.indices.len()]);
        for (p, minimum) in [(top, 200), (lower, 200)] {
            assert!(p.mesh.indices.len() > minimum);
            assert_eq!(p.mesh.positions.len(), p.mesh.uvs.len());
            assert_eq!(p.mesh.positions.len(), p.mesh.normals.len());
            assert!(p.mesh.positions.iter().flatten().all(|x| x.is_finite()));
            assert!(
                p.mesh
                    .normals
                    .iter()
                    .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-3)
            );
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < p.mesh.positions.len())
            );
            for &triangle in p.mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = triangle.map(|i| p.mesh.positions[i as usize]);
                let u = std::array::from_fn::<_, 3, _>(|j| b[j] - a[j]);
                let v = std::array::from_fn::<_, 3, _>(|j| c[j] - a[j]);
                let cross = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                assert!(
                    cross.iter().map(|x| x * x).sum::<f32>() > 1e-26,
                    "degenerate garment triangle"
                );
            }
            let mut used = vec![false; p.mesh.positions.len()];
            for &i in &p.mesh.indices {
                used[i as usize] = true;
            }
            assert!(used.into_iter().all(|v| v));
        }
        assert!(character_glb(editor.character()).unwrap().len() > 750_000);
    }
    assert!(colors.windows(2).all(|w| w[0] != w[1]));
    assert!(counts.windows(2).all(|w| w[0] != w[1]));
}
#[test]
fn garments_follow_the_same_deformed_anatomy_not_static_neutral_coordinates() {
    for value in [-1000, 1000] {
        let mut e = Editor::default();
        for m in Morph::ALL {
            e.apply(Command::SetMorph(m, value)).unwrap();
        }
        let scene = character_scene(e.character()).unwrap();
        let skin = part(&scene.parts, "Skin palette");
        // Every clothing vertex is a body vertex with positive clearance
        // along its deformed skin normal. Precompute exact float bit keys.
        use std::collections::BTreeSet;
        for (name, clearance) in [("Fitted top", 0.008f32), ("Fitted bottoms", 0.004f32)] {
            let expected: BTreeSet<_> = skin
                .mesh
                .positions
                .iter()
                .zip(&skin.mesh.normals)
                .map(|(p, n)| {
                    std::array::from_fn::<_, 3, _>(|i| (p[i] + n[i] * clearance).to_bits())
                })
                .collect();
            let garment = part(&scene.parts, name);
            let mut clipped = 0;
            for &p in &garment.mesh.positions {
                if !expected.contains(&p.map(f32::to_bits)) {
                    assert_eq!(name, "Fitted top", "only neckline may interpolate");
                    assert!(
                        common::clipped_anchor(&skin.mesh, p, clearance).is_some(),
                        "clipped neckline lost its body edge"
                    );
                    clipped += 1;
                }
            }
            if name == "Fitted top" {
                assert!(
                    clipped > 20,
                    "neckline must contain shared interpolated edges"
                );
            }
        }
    }
}

#[test]
fn jersey_has_a_curved_neckline_that_covers_the_shoulders() {
    let scene = character_scene(&formwright_engine::Character::default()).unwrap();
    let top = part(&scene.parts, "Fitted top");
    let front_center = top
        .mesh
        .positions
        .iter()
        .filter(|p| p[0].abs() < 0.025 && p[2] > 0.02)
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let outer_shoulder = top
        .mesh
        .positions
        .iter()
        .filter(|p| p[0].abs() > 0.09 && p[0].abs() < 0.16)
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        outer_shoulder - front_center > 0.028,
        "flat collar: center {front_center} outer {outer_shoulder}"
    );
}
