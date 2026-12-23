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
        let original = formwright_geometry::standing_body(e.character());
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
            let edges = common::AnchorEdges::new(&original, 0.);
            let original_offsets: BTreeSet<_> = original
                .positions
                .iter()
                .zip(&original.normals)
                .map(|(p, n)| {
                    std::array::from_fn::<_, 3, _>(|j| (p[j] + n[j] * clearance).to_bits())
                })
                .collect();
            let mut clipped = 0;
            for (&p, &n) in garment.mesh.positions.iter().zip(&garment.mesh.normals) {
                assert!(
                    expected.contains(&p.map(f32::to_bits)),
                    "no identical skin anchor for {name}"
                );
                if !original_offsets.contains(&p.map(f32::to_bits)) {
                    let anchor = std::array::from_fn(|j| p[j] - n[j] * clearance);
                    assert!(
                        edges.find(anchor).is_some(),
                        "clipped garment lost its original body edge"
                    );
                    clipped += 1;
                }
            }
            assert!(clipped > 20, "{name} must contain shared interpolated hems");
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

#[test]
fn subdivided_skin_has_no_open_edges_below_eye_apertures() {
    use std::collections::BTreeMap;
    for outfit in 0..Appearance::Outfit.count() {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetAppearance(Appearance::Outfit, outfit))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let mut vertices = BTreeMap::new();
        let ids: Vec<_> = skin
            .positions
            .iter()
            .map(|p| {
                let next = vertices.len();
                *vertices.entry(p.map(f32::to_bits)).or_insert(next)
            })
            .collect();
        let mut edges = BTreeMap::<(usize, usize), (usize, i32)>::new();
        for t in skin.indices.as_chunks::<3>().0 {
            for j in 0..3 {
                let (a, b) = (t[j] as usize, t[(j + 1) % 3] as usize);
                if skin.positions[a][1] >= 1.55 || skin.positions[b][1] >= 1.55 {
                    continue;
                }
                let (a, b) = (ids[a], ids[b]);
                assert_ne!(a, b, "collapsed split skin edge");
                let e = edges.entry((a.min(b), a.max(b))).or_default();
                e.0 += 1;
                e.1 += if a < b { 1 } else { -1 };
            }
        }
        let bad = edges.values().filter(|e| **e != (2, 0)).count();
        assert_eq!(
            bad, 0,
            "open or misoriented edges below eyes, outfit {outfit}"
        );
    }
}

#[test]
fn tank_has_two_open_armholes_instead_of_outer_shoulder_flaps() {
    let mut e = Editor::default();
    e.apply(Command::SetAppearance(Appearance::Outfit, 2))
        .unwrap();
    let scene = character_scene(e.character()).unwrap();
    let top = &part(&scene.parts, "Fitted top").mesh;
    // Weld exact coincident seam vertices, then identify four separate
    // openings (two armholes, neck, hem). A merged neck/armhole would
    // remove the actual shoulder strap even if the silhouette looked slim.
    use std::collections::{BTreeMap, BTreeSet};
    let mut vertices = BTreeMap::new();
    let ids: Vec<_> = top
        .positions
        .iter()
        .map(|p| {
            let next = vertices.len();
            *vertices.entry(p.map(f32::to_bits)).or_insert(next)
        })
        .collect();
    let mut edges = BTreeMap::<(usize, usize), usize>::new();
    for triangle in top.indices.as_chunks::<3>().0 {
        for j in 0..3 {
            let a = ids[triangle[j] as usize];
            let b = ids[triangle[(j + 1) % 3] as usize];
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let mut border = BTreeMap::<usize, Vec<usize>>::new();
    for ((a, b), n) in edges {
        if n == 1 {
            border.entry(a).or_default().push(b);
            border.entry(b).or_default().push(a);
        }
    }
    let mut remaining: BTreeSet<_> = border.keys().copied().collect();
    let mut openings = 0;
    while let Some(v) = remaining.pop_first() {
        openings += 1;
        let mut stack = vec![v];
        while let Some(a) = stack.pop() {
            for &b in &border[&a] {
                if remaining.remove(&b) {
                    stack.push(b);
                }
            }
        }
    }
    assert_eq!(openings, 4, "shoulder straps must join front and back");
    let outermost = top
        .positions
        .iter()
        .filter(|p| p[1] > 1.22 && p[1] < 1.36)
        .map(|p| p[0].abs())
        .fold(0_f32, f32::max);
    assert!(outermost < 0.17, "fabric protrudes onto arm: {outermost}");
    for sign in [-1., 1.] {
        assert!(
            top.positions
                .iter()
                .any(|p| p[0] * sign > 0.10 && p[1] > 1.39),
            "missing shoulder strap"
        );
        assert!(
            top.positions
                .iter()
                .any(|p| p[0] * sign > 0.12 && p[1] > 1.18 && p[1] < 1.24),
            "missing side of torso"
        );
    }
    assert!(
        top.positions
            .iter()
            .any(|p| p[0].abs() < 0.03 && p[1] > 1.2 && p[2] > 0.09)
    );
}

#[test]
fn fitted_fabric_detail_is_local_and_stable_across_morph_and_pose() {
    use formwright_engine::Joint;
    for outfit in 0..Appearance::Outfit.count() {
        let mut e = Editor::default();
        e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
            .unwrap();
        let neutral = character_scene(e.character()).unwrap();
        for (m, v) in [
            (Morph::Height, 650),
            (Morph::BodyMass, 850),
            (Morph::ShoulderWidth, 700),
            (Morph::HipWidth, -800),
            (Morph::ArmLength, 800),
        ] {
            e.apply(Command::SetMorph(m, v)).unwrap();
        }
        for (j, v) in [
            (Joint::LeftArmRaise, 400),
            (Joint::LeftElbowBend, 650),
            (Joint::RightHipFlex, 450),
            (Joint::RightKneeBend, 700),
        ] {
            e.apply(Command::SetJoint(j, v)).unwrap();
        }
        let shaped = character_scene(e.character()).unwrap();
        for name in ["Fitted top", "Fitted bottoms"] {
            let a = part(&neutral.parts, name);
            let b = part(&shaped.parts, name);
            let tint = a.tints.as_ref().expect("original fabric multipliers");
            assert_eq!(tint.len(), a.mesh.positions.len());
            assert!(
                tint.iter()
                    .all(|c| c[0] >= 190 && c[0] == c[1] && c[1] == c[2] && c[3] == 255)
            );
            assert!(
                tint.iter().filter(|c| c[0] < 210).count() > 40,
                "{name} missing hem detail"
            );
            assert!(
                tint.iter().filter(|c| c[0] >= 245).count() > tint.len() / 3,
                "{name} excessive darkness"
            );
            assert_eq!(a.tints, b.tints, "{name} moved fabric detail in atlas");
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_ne!(a.mesh.positions, b.mesh.positions);
        }
    }
}

#[test]
fn independent_garment_color_overrides_do_not_change_meshes_or_tints() {
    let mut e = Editor::default();
    let base = character_scene(e.character()).unwrap();
    let initial = e.character().encode();
    for index in 1..Appearance::TopColor.count() {
        e.apply(Command::SetAppearance(Appearance::TopColor, index))
            .unwrap();
        let next = character_scene(e.character()).unwrap();
        assert_ne!(
            part(&base.parts, "Fitted top").material.color,
            part(&next.parts, "Fitted top").material.color
        );
        for (a, b) in base.parts.iter().zip(&next.parts) {
            assert_eq!(a.mesh.positions, b.mesh.positions);
            assert_eq!(a.mesh.normals, b.mesh.normals);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.tints, b.tints);
            if a.material.name != "Fitted top" {
                assert_eq!(a.material.color, b.material.color);
            }
        }
    }
    e.apply(Command::SetAppearance(Appearance::TopColor, 0))
        .unwrap();
    e.apply(Command::SetAppearance(Appearance::BottomColor, 4))
        .unwrap();
    let next = character_scene(e.character()).unwrap();
    assert_eq!(
        part(&base.parts, "Fitted top").material.color,
        part(&next.parts, "Fitted top").material.color
    );
    assert_ne!(
        part(&base.parts, "Fitted bottoms").material.color,
        part(&next.parts, "Fitted bottoms").material.color
    );
    e.apply(Command::SetAppearance(Appearance::Outfit, 2))
        .unwrap();
    let changed_outfit = character_scene(e.character()).unwrap();
    assert_eq!(
        part(&changed_outfit.parts, "Fitted bottoms").material.color,
        part(&next.parts, "Fitted bottoms").material.color
    );
    e.apply(Command::SetAppearance(Appearance::BottomColor, 0))
        .unwrap();
    e.apply(Command::SetAppearance(Appearance::Outfit, 0))
        .unwrap();
    assert_eq!(e.character().encode(), initial);
}
