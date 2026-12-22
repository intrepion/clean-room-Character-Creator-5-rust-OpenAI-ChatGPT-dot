use formwright_engine::{Appearance, Character, Command, Editor, Morph};
use formwright_geometry::{bust, glb};
use std::collections::BTreeMap;
fn modified(field: Morph, amount: i16) -> Character {
    let mut editor = Editor::default();
    editor.apply(Command::SetMorph(field, amount)).unwrap();
    editor.character().clone()
}
#[test]
fn neutral_bust_has_closed_consistent_topology_and_valid_attributes() {
    let mesh = bust(&Character::default());
    assert!(mesh.positions.len() > 1000);
    assert_eq!(mesh.positions.len(), mesh.normals.len());
    assert_eq!(mesh.positions.len(), mesh.uvs.len());
    assert_eq!(mesh.indices.len() % 3, 0);
    let mut canonical = BTreeMap::new();
    let mut welded = Vec::new();
    for (i, p) in mesh.positions.iter().enumerate() {
        assert!(p.iter().all(|x| x.is_finite()));
        let key = p.map(f32::to_bits);
        let n = canonical.len();
        welded.push(*canonical.entry(key).or_insert(n));
        let normal = mesh.normals[i];
        assert!((normal.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 0.0001);
        assert!(mesh.uvs[i].iter().all(|v| (0.0..=1.0).contains(v)));
    }
    let mut edges = BTreeMap::<(usize, usize), (usize, i32)>::new();
    let mut volume = 0.0;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [
            welded[t[0] as usize],
            welded[t[1] as usize],
            welded[t[2] as usize],
        ];
        assert!(a != b && b != c && a != c);
        for (a, b) in [(a, b), (b, c), (c, a)] {
            let (key, sign) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
            let e = edges.entry(key).or_default();
            e.0 += 1;
            e.1 += sign;
        }
        let [p, q, r] = [
            mesh.positions[t[0] as usize],
            mesh.positions[t[1] as usize],
            mesh.positions[t[2] as usize],
        ];
        volume += p[0] * (q[1] * r[2] - q[2] * r[1])
            + p[1] * (q[2] * r[0] - q[0] * r[2])
            + p[2] * (q[0] * r[1] - q[1] * r[0]);
    }
    assert!(volume > 0.0);
    assert!(edges.values().all(|x| *x == (2, 0)));
    assert_eq!(
        canonical.len() as i64 - edges.len() as i64 + mesh.indices.len() as i64 / 3,
        2
    );
}
#[test]
fn head_morphs_change_geometry_without_changing_topology() {
    let neutral = bust(&Character::default());
    for field in [
        Morph::Height,
        Morph::ShoulderWidth,
        Morph::HeadWidth,
        Morph::JawWidth,
        Morph::NoseWidth,
        Morph::EyeSpacing,
        Morph::BrowHeight,
        Morph::ChinDepth,
    ] {
        let a = bust(&modified(field, -1000));
        let b = bust(&modified(field, 1000));
        assert_eq!(a.indices, neutral.indices);
        assert_eq!(b.indices, neutral.indices);
        assert_eq!(a.uvs, b.uvs);
        assert_ne!(a.positions, b.positions);
        assert!(
            a.normals
                .iter()
                .chain(&b.normals)
                .all(|p| p.iter().all(|x| x.is_finite()))
        );
    }
}
#[test]
fn glb_is_versioned_and_changes_with_project() {
    let a = glb(&Character::default());
    assert_eq!(&a[..4], b"glTF");
    assert_eq!(u32::from_le_bytes(a[4..8].try_into().unwrap()), 2);
    assert_eq!(
        u32::from_le_bytes(a[8..12].try_into().unwrap()) as usize,
        a.len()
    );
    let b = glb(&modified(Morph::JawWidth, 500));
    assert_ne!(a, b);
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 5))
        .unwrap();
    assert_ne!(a, glb(editor.character()));
    assert_eq!(a, glb(&Character::default()));
}
