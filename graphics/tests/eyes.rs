use formwright_engine::{Appearance, Character, Command, Editor, Morph};
use formwright_geometry::{Part, character_glb, character_scene};
fn part<'a>(parts: &'a [Part], name: &str) -> &'a Part {
    parts.iter().find(|p| p.material.name == name).unwrap()
}
#[test]
fn original_eye_layers_have_finite_valid_meshes() {
    let scene = character_scene(&Character::default()).expect("eye centres in skin surface");
    for name in ["Skin palette", "Sclera", "Iris", "Pupil", "Eyelid skin"] {
        let p = part(&scene.parts, name);
        assert!(!p.mesh.indices.is_empty());
        assert_eq!(p.mesh.positions.len(), p.mesh.uvs.len());
        assert_eq!(p.mesh.positions.len(), p.mesh.normals.len());
        assert!(p.mesh.positions.iter().flatten().all(|v| v.is_finite()));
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
    }
    let iris = part(&scene.parts, "Iris");
    assert!(iris.mesh.positions.iter().any(|p| p[0] < 0.0));
    assert!(iris.mesh.positions.iter().any(|p| p[0] > 0.0));
}
#[test]
fn eye_color_changes_material_without_geometry_and_spacing_changes_placement() {
    let neutral = character_scene(&Character::default()).unwrap();
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Eyes, 3))
        .unwrap();
    let recolored = character_scene(editor.character()).unwrap();
    assert_ne!(
        part(&neutral.parts, "Iris").material.color,
        part(&recolored.parts, "Iris").material.color
    );
    assert!(
        part(&neutral.parts, "Iris").mesh.positions
            == part(&recolored.parts, "Iris").mesh.positions
    );
    editor
        .apply(Command::SetMorph(Morph::EyeSpacing, 1000))
        .unwrap();
    let wider = character_scene(editor.character()).unwrap();
    let rightmost = |parts: &[Part]| {
        part(parts, "Iris")
            .mesh
            .positions
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max)
    };
    assert!(rightmost(&wider.parts) > rightmost(&neutral.parts));
}
#[test]
fn full_scene_export_supports_material_layers_and_extreme_face_parameters() {
    for amount in [-1000, 1000] {
        let mut editor = Editor::default();
        for m in Morph::ALL {
            editor.apply(Command::SetMorph(m, amount)).unwrap();
        }
        let bytes = character_glb(editor.character()).expect("valid scene");
        assert_eq!(&bytes[..4], b"glTF");
        assert_eq!(
            u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize,
            bytes.len()
        );
    }
}

#[test]
fn colored_globe_bands_weld_into_two_closed_spheres() {
    use std::collections::BTreeMap;
    let scene = character_scene(&Character::default()).unwrap();
    let mut positions = BTreeMap::new();
    let mut edges = BTreeMap::<(usize, usize), (usize, i32)>::new();
    let mut triangles = 0;
    for name in ["Sclera", "Iris", "Pupil"] {
        let mesh = &part(&scene.parts, name).mesh;
        let mut ids = Vec::new();
        for p in &mesh.positions {
            let n = positions.len();
            ids.push(*positions.entry(p.map(f32::to_bits)).or_insert(n));
        }
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| ids[i as usize]);
            assert!(a != b && b != c && c != a);
            for (a, b) in [(a, b), (b, c), (c, a)] {
                let (key, s) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
                let e = edges.entry(key).or_default();
                e.0 += 1;
                e.1 += s;
            }
            triangles += 1;
        }
    }
    assert!(edges.values().all(|x| *x == (2, 0)));
    assert_eq!(positions.len() as i64 - edges.len() as i64 + triangles, 4);
}
