use formwright_engine::{Appearance, Command, Editor, Morph};
use formwright_geometry::{Part, character_glb, character_scene};
fn hair(parts: &[Part]) -> &Part {
    parts
        .iter()
        .find(|p| p.material.name == "Original sculpted hair")
        .expect("hair primitive")
}
#[test]
fn all_hair_presets_produce_distinct_original_valid_scalp_meshes() {
    let mut editor = Editor::default();
    let mut colors = Vec::new();
    let mut meshes = Vec::new();
    for style in 0..Appearance::Hair.count() {
        editor
            .apply(Command::SetAppearance(Appearance::Hair, style))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let p = hair(&scene.parts);
        colors.push(p.material.color);
        assert!(p.mesh.indices.len() > 300);
        assert_eq!(p.mesh.positions.len(), p.mesh.normals.len());
        assert_eq!(p.mesh.positions.len(), p.mesh.uvs.len());
        assert!(p.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(
            p.mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-3)
        );
        assert!(
            p.mesh
                .indices
                .iter()
                .all(|&i| (i as usize) < p.mesh.positions.len())
        );
        assert!(p.mesh.positions.iter().all(|v| v[1] > 1.55));
        let left = p
            .mesh
            .positions
            .iter()
            .map(|v| v[0])
            .fold(f32::INFINITY, f32::min);
        let right = p
            .mesh
            .positions
            .iter()
            .map(|v| v[0])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(left < -0.05 && right > 0.05);
        meshes.push(p.mesh.positions.clone());
        assert!(character_glb(editor.character()).unwrap().len() > 750_000);
    }
    assert!(colors.windows(2).all(|x| x[0] != x[1]));
    assert!(meshes.windows(2).all(|x| x[0] != x[1]));
}
#[test]
fn scalp_stays_on_morphed_head_and_preserves_preset_topology() {
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Hair, 2))
        .unwrap();
    let neutral = character_scene(editor.character()).unwrap();
    let base = hair(&neutral.parts);
    for value in [-1000, 1000] {
        for m in Morph::ALL {
            editor.apply(Command::SetMorph(m, value)).unwrap();
        }
        let scene = character_scene(editor.character()).unwrap();
        let p = hair(&scene.parts);
        assert_eq!(p.mesh.indices, base.mesh.indices);
        assert_ne!(p.mesh.positions, base.mesh.positions);
        let skin = scene
            .parts
            .iter()
            .find(|p| p.material.name == "Skin palette")
            .unwrap();
        let top = |part: &Part| {
            part.mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(top(p) > top(skin));
        for q in &p.mesh.positions {
            let nearest = skin
                .mesh
                .positions
                .iter()
                .map(|v| q.iter().zip(v).map(|(a, b)| (a - b) * (a - b)).sum::<f32>())
                .fold(f32::INFINITY, f32::min);
            assert!(
                nearest < 0.001,
                "hair detached from morphed scalp: {nearest}"
            );
        }
    }
}
