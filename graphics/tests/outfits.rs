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
            assert!(
                garment
                    .mesh
                    .positions
                    .iter()
                    .all(|p| expected.contains(&p.map(f32::to_bits)))
            );
        }
    }
}
