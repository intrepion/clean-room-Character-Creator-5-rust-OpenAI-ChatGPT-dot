use formwright_engine::{Appearance, Command, Editor, ProportionPreset};
use formwright_geometry::{character_glb, character_scene, rigged_character_glb};

#[test]
fn every_starting_shape_has_distinct_valid_scene_for_each_outfit() {
    use std::collections::HashSet;
    let mut shapes = HashSet::new();
    let mut dimensions = Vec::new();
    for preset in ProportionPreset::ALL {
        let mut e = Editor::default();
        e.apply_preset(preset);
        for outfit in 0..Appearance::Outfit.count() {
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                .unwrap();
            let scene = character_scene(e.character()).expect("valid preset");
            for part in &scene.parts {
                assert!(!part.mesh.indices.is_empty());
                assert!(part.mesh.positions.iter().flatten().all(|p| p.is_finite()));
                assert!(part.mesh.normals.iter().flatten().all(|p| p.is_finite()));
                assert!(
                    part.mesh
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < part.mesh.positions.len())
                );
            }
            if outfit == 0 {
                let mut height = f32::NEG_INFINITY;
                let mut width = 0_f32;
                for v in scene.parts.iter().flat_map(|p| &p.mesh.positions) {
                    height = height.max(v[1]);
                    width = width.max(v[0].abs());
                }
                dimensions.push((height, width));
                assert!(shapes.insert(character_glb(e.character()).unwrap()));
                assert!(rigged_character_glb(e.character()).is_some());
            }
        }
    }
    assert_eq!(shapes.len(), 4);
    assert!(dimensions[1].0 > dimensions[0].0 + 0.03);
    assert!(dimensions[3].0 < dimensions[0].0 - 0.03);
    assert!(dimensions[2].1 > dimensions[0].1 + 0.01);
}
