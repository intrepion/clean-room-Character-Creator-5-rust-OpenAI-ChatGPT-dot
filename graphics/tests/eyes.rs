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

// Front ray through each pupil: the deformed skin must have an actual
// opening, not an eyeball stuck over an uninterrupted face.
fn front_z(mesh: &formwright_geometry::Mesh, x: f32, y: f32) -> f32 {
    let mut max_z = f32::NEG_INFINITY;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
        let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
        let (vx, vy) = (c[0] - a[0], c[1] - a[1]);
        let det = ux * vy - uy * vx;
        if det.abs() < 1e-12 {
            continue;
        }
        let u = ((x - a[0]) * vy - (y - a[1]) * vx) / det;
        let v = (ux * (y - a[1]) - uy * (x - a[0])) / det;
        if u >= -1e-5 && v >= -1e-5 && u + v <= 1. + 1e-5 {
            max_z = max_z.max(a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]));
        }
    }
    max_z
}
#[test]
fn through_pupil_skin_is_open_and_globe_sits_deeper_in_socket() {
    for value in [-1000, 0, 1000] {
        let mut e = Editor::default();
        for m in Morph::ALL {
            e.apply(Command::SetMorph(m, value)).unwrap();
        }
        let scene = character_scene(e.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let complete = formwright_geometry::standing_body(e.character());
        let pupil = &part(&scene.parts, "Pupil").mesh;
        for eye in pupil.positions.chunks_exact(pupil.positions.len() / 2) {
            let [x, y, z] = eye[0]; // forward pole
            let original = front_z(&complete, x, y);
            let cut = front_z(skin, x, y);
            assert!(cut < 0., "front skin still obstructs pupil: {cut}");
            assert!(
                (0.0..0.0035).contains(&(z - original)),
                "globe protrudes too far: {}",
                z - original
            );
            assert!(
                front_z(skin, x, y + 0.014) > 0.02,
                "brow skin removed unnecessarily"
            );
        }
    }
}

#[test]
fn original_brows_and_lips_follow_morphed_face_and_hair_palette() {
    let mut e = Editor::default();
    let neutral = character_scene(e.character()).unwrap();
    let brow = part(&neutral.parts, "Eyebrows");
    let lip = part(&neutral.parts, "Lips");
    assert!(brow.mesh.positions.iter().any(|p| p[0] < 0.));
    assert!(brow.mesh.positions.iter().any(|p| p[0] > 0.));
    for (p, min, max) in [(brow, 1.67, 1.71), (lip, 1.58, 1.61)] {
        assert!(p.mesh.positions.iter().all(|p| p[1] > min && p[1] < max));
        assert!(p.mesh.indices.len() > 100);
        assert!(
            p.mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-3)
        );
    }
    e.apply(Command::SetAppearance(Appearance::Hair, 3))
        .unwrap();
    let silver = character_scene(e.character()).unwrap();
    assert_ne!(
        brow.material.color,
        part(&silver.parts, "Eyebrows").material.color
    );
    assert_eq!(
        brow.mesh.positions,
        part(&silver.parts, "Eyebrows").mesh.positions
    );
    e.apply(Command::SetMorph(Morph::BrowHeight, 1000)).unwrap();
    e.apply(Command::SetAppearance(Appearance::Skin, 5))
        .unwrap();
    let changed = character_scene(e.character()).unwrap();
    assert_ne!(
        brow.mesh.positions,
        part(&changed.parts, "Eyebrows").mesh.positions
    );
    assert_ne!(
        lip.material.color,
        part(&changed.parts, "Lips").material.color
    );
}

#[test]
fn eye_aperture_has_a_broader_natural_lid_outline() {
    let scene = character_scene(&Character::default()).unwrap();
    let lids = part(&scene.parts, "Eyelid skin");
    for eye in lids
        .mesh
        .positions
        .chunks_exact(lids.mesh.positions.len() / 2)
    {
        let rim = &eye[..49];
        let x_min = rim.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let x_max = rim.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
        let y_min = rim.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let y_max = rim.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!(x_max - x_min >= 0.024 && y_max - y_min >= 0.010);
        let outside_y = if rim[0][0] > 0. {
            rim[0][1] - rim[24][1]
        } else {
            rim[24][1] - rim[0][1]
        };
        assert!(
            outside_y > 0.001,
            "outer canthus must sit slightly higher: {outside_y}"
        );
    }
}

#[test]
fn original_skin_tint_is_bounded_varied_and_pose_invariant() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = character_scene(editor.character()).unwrap();
    let skin = part(&neutral.parts, "Skin palette");
    let tints = skin.tints.as_ref().expect("authored bind skin colors");
    assert_eq!(tints.len(), skin.mesh.positions.len());
    assert_eq!(skin.vertex_tint(0), tints[0]);
    assert_eq!(part(&neutral.parts, "Pupil").vertex_tint(0), [255; 4]);
    assert!(
        tints
            .iter()
            .all(|v| v[3] == 255 && v[..3].iter().all(|&c| c >= 225))
    );
    assert!(tints.iter().any(|v| v[0] > v[1] && v[1] > v[2]));
    assert!(
        tints
            .iter()
            .any(|v| v[0] == 255 && v[1] == 255 && v[2] == 255)
    );
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 300))
        .unwrap();
    let posed = character_scene(editor.character()).unwrap();
    assert_eq!(
        part(&posed.parts, "Skin palette").tints.as_ref(),
        Some(tints)
    );
    assert_eq!(
        part(&posed.parts, "Eyelid skin").tints,
        part(&neutral.parts, "Eyelid skin").tints
    );
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 7))
        .unwrap();
    let recolored = character_scene(editor.character()).unwrap();
    assert_eq!(
        part(&recolored.parts, "Skin palette").tints.as_ref(),
        Some(tints)
    );
    assert_ne!(
        part(&recolored.parts, "Skin palette").material.color,
        skin.material.color
    );
}

#[test]
fn closed_lips_have_a_subtle_continuous_division() {
    let mut e = Editor::default();
    let neutral = character_scene(e.character()).unwrap();
    let seam = part(&neutral.parts, "Lip division");
    let lip = part(&neutral.parts, "Lips");
    assert!(
        seam.material
            .color
            .iter()
            .zip(lip.material.color)
            .all(|(x, y)| *x < y && *x > y * 0.40)
    );
    assert!(
        seam.mesh
            .positions
            .iter()
            .all(|p| (1.59..1.605).contains(&p[1]))
    );
    assert!(
        seam.mesh.positions.iter().any(|p| p[0] < -0.02)
            && seam.mesh.positions.iter().any(|p| p[0] > 0.02)
    );
    e.apply(Command::SetJoint(formwright_engine::Joint::HeadYaw, 350))
        .unwrap();
    let posed = character_scene(e.character()).unwrap();
    assert_ne!(
        seam.mesh.positions,
        part(&posed.parts, "Lip division").mesh.positions
    );
}

#[test]
fn iris_has_original_radial_fibers_limbal_ring_and_pose_stable_tint() {
    use formwright_engine::Joint;
    use std::f32::consts::PI;
    let mut editor = Editor::default();
    let scene = character_scene(editor.character()).unwrap();
    let iris = part(&scene.parts, "Iris");
    assert!(iris.material.has_vertex_tint());
    let band = |r: f32| {
        (0..48)
            .map(|j| {
                iris.material
                    .vertex_tint([j as f32 / 48., (0.25 + 0.27 * r) / PI])[0]
            })
            .collect::<Vec<_>>()
    };
    let middle = band(0.5);
    let edge = band(1.);
    assert!(middle.iter().max().unwrap() - middle.iter().min().unwrap() > 20);
    assert!(
        edge.iter().max().unwrap() < middle.iter().min().unwrap(),
        "limbal ring must be darker than mid-stroma"
    );
    for r in [0., 0.25, 0.5, 0.75, 1.] {
        let v = (0.25 + 0.27 * r) / PI;
        assert_eq!(
            iris.material.vertex_tint([0., v]),
            iris.material.vertex_tint([1., v])
        );
    }
    let colors: Vec<_> = (0..iris.mesh.positions.len())
        .map(|i| iris.vertex_tint(i))
        .collect();
    assert!(
        colors
            .iter()
            .all(|c| c[3] == 255 && c[..3].iter().all(|&x| x >= 100))
    );
    editor
        .apply(Command::SetAppearance(Appearance::Eyes, 1))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 300))
        .unwrap();
    let other = character_scene(editor.character()).unwrap();
    let posed = part(&other.parts, "Iris");
    assert_ne!(posed.material.color, iris.material.color);
    assert_ne!(posed.mesh.positions, iris.mesh.positions);
    assert_eq!(
        colors,
        (0..posed.mesh.positions.len())
            .map(|i| posed.vertex_tint(i))
            .collect::<Vec<_>>()
    );
}

#[test]
fn eyelid_has_discrete_lash_margin_and_soft_upper_crease() {
    let scene = character_scene(&Character::default()).unwrap();
    let lids = part(&scene.parts, "Eyelid skin");
    let tint = lids.tints.as_ref().unwrap();
    let sample = |u: f32, v: f32| {
        let i = lids
            .mesh
            .uvs
            .iter()
            .position(|uv| (uv[0] - u).abs() < 1e-6 && (uv[1] - v).abs() < 1e-6)
            .unwrap();
        tint[i]
    };
    let upper = sample(0.25, 0.);
    let lower = sample(0.75, 0.);
    let crease = sample(0.25, 0.5);
    let shoulder = sample(0.25, 0.75);
    let outer = sample(0.25, 1.);
    assert!(
        i32::from(upper[0]) + 25 < i32::from(outer[0]),
        "upper margin should be darker than skin"
    );
    assert!(
        i32::from(upper[0]) + 8 < i32::from(lower[0]),
        "upper rim has more occlusion"
    );
    assert!(
        i32::from(crease[0]) + 6 < i32::from(shoulder[0]),
        "crease should blend into outer skin"
    );
    assert_eq!(
        outer[0], 255,
        "outermost skin boundary must retain original red"
    );
    assert!(
        tint.iter()
            .all(|c| c[3] == 255 && c[..3].iter().all(|&v| v >= 155))
    );
    for v in [0., 0.25, 0.5, 0.75, 1.] {
        assert_eq!(sample(0., v), sample(1., v));
    }
}

#[test]
fn four_new_face_controls_change_their_own_landmarks() {
    let apply = |m, value| {
        let mut editor = Editor::default();
        editor.apply(Command::SetMorph(m, value)).unwrap();
        character_scene(editor.character()).unwrap()
    };
    let measure =
        |scene: &formwright_geometry::Scene, name: &str, coordinate: usize, center: bool| {
            let points = &part(&scene.parts, name).mesh.positions;
            points
                .iter()
                .filter(|p| !center || p[0].abs() < 0.005 && (1.61..1.65).contains(&p[1]))
                .map(|p| p[coordinate].abs())
                .fold(f32::NEG_INFINITY, f32::max)
        };
    let narrow = apply(Morph::MouthWidth, -1000);
    let wide = apply(Morph::MouthWidth, 1000);
    assert!(measure(&wide, "Lips", 0, false) - measure(&narrow, "Lips", 0, false) > 0.009);
    let flat = apply(Morph::NoseProjection, -1000);
    let long = apply(Morph::NoseProjection, 1000);
    assert!(
        measure(&long, "Skin palette", 2, true) - measure(&flat, "Skin palette", 2, true) > 0.008
    );
    let ear = |scene: &formwright_geometry::Scene| {
        part(&scene.parts, "Skin palette")
            .mesh
            .positions
            .iter()
            .filter(|p| (1.62..1.69).contains(&p[1]))
            .map(|p| p[0].abs())
            .fold(f32::NEG_INFINITY, f32::max)
    };
    assert!(
        ear(&apply(Morph::EarProjection, 1000)) - ear(&apply(Morph::EarProjection, -1000)) > 0.005
    );
    let aperture = |scene: &formwright_geometry::Scene| {
        let mesh = &part(&scene.parts, "Eyelid skin").mesh;
        let rim = &mesh.positions[..49];
        let lo = rim.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let hi = rim.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        hi - lo
    };
    assert!(
        aperture(&apply(Morph::EyeOpening, 1000)) - aperture(&apply(Morph::EyeOpening, -1000))
            > 0.003
    );
}

#[test]
fn smile_and_frown_change_both_mouth_corners_without_moving_center() {
    let mut e = Editor::default();
    let measure = |c: &Character| {
        let scene = character_scene(c).unwrap();
        let lip = &part(&scene.parts, "Lip division").mesh;
        let extent = lip.positions.iter().map(|p| p[0].abs()).fold(0., f32::max);
        let average = |sign: f32| {
            let points: Vec<_> = lip
                .positions
                .iter()
                .filter(|p| {
                    if sign == 0. {
                        p[0].abs() < extent * 0.10
                    } else {
                        p[0] * sign > extent * 0.90
                    }
                })
                .map(|p| p[1])
                .collect();
            points.iter().sum::<f32>() / points.len() as f32
        };
        [average(-1.), average(0.), average(1.)]
    };
    let neutral = measure(e.character());
    e.apply(Command::SetMorph(Morph::Smile, 1000)).unwrap();
    let smile = measure(e.character());
    e.apply(Command::SetMorph(Morph::Smile, -1000)).unwrap();
    let frown = measure(e.character());
    for i in [0, 2] {
        assert!(
            smile[i] - neutral[i] > 0.004,
            "smile {smile:?} neutral {neutral:?}"
        );
        assert!(neutral[i] - frown[i] > 0.004, "frown {frown:?}");
    }
    assert!((smile[1] - neutral[1]).abs() < 0.001);
    assert!((frown[1] - neutral[1]).abs() < 0.001);
    assert!(formwright_geometry::rigged_character_glb(e.character()).is_some());
}

#[test]
fn face_framing_target_tracks_actual_pupils_after_morphing_and_posing() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = formwright_geometry::face_view_target(editor.character());
    assert!((neutral - 1.65).abs() < 0.01);
    for (height, leg, bend) in [(-1000, 1000, -250), (1000, -1000, 350), (1000, 1000, 0)] {
        editor
            .apply(Command::SetMorph(Morph::Height, height))
            .unwrap();
        editor
            .apply(Command::SetMorph(Morph::LegLength, leg))
            .unwrap();
        editor
            .apply(Command::SetJoint(Joint::SpineBend, bend))
            .unwrap();
        let target = formwright_geometry::face_view_target(editor.character());
        let scene = character_scene(editor.character()).unwrap();
        let pupils = &part(&scene.parts, "Pupil").mesh.positions;
        let mean = pupils.iter().map(|p| p[1]).sum::<f32>() / pupils.len() as f32;
        assert!(
            (target - mean).abs() < 0.085,
            "focus {target} pupils {mean}"
        );
        if bend == 0 {
            assert!((target - neutral).abs() > 0.1);
        }
    }
}

#[test]
fn exposed_limb_tints_add_local_warmth_without_baking_lights_or_pose() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Outfit, 2))
        .unwrap();
    let scene = character_scene(editor.character()).unwrap();
    let skin = part(&scene.parts, "Skin palette");
    let colors = skin.tints.as_ref().unwrap();
    for side in [-1., 1.] {
        let warmest = |region: fn([f32; 3]) -> bool| {
            skin.mesh
                .positions
                .iter()
                .zip(colors)
                .filter(|(p, _)| p[0] * side > 0. && region(p.map(f32::abs)))
                .map(|(_, c)| c[0] - c[1])
                .max()
                .unwrap()
        };
        assert!(warmest(|p| (0.46..0.54).contains(&p[1]) && p[0] < 0.16) >= 5);
        assert!(warmest(|p| (1.06..1.13).contains(&p[1]) && p[0] > 0.21) >= 5);
        assert!(warmest(|p| (0.74..0.87).contains(&p[1]) && p[0] > 0.28) >= 5);
        assert_eq!(warmest(|p| (0.24..0.29).contains(&p[1]) && p[0] < 0.17), 0);
    }
    editor
        .apply(Command::SetJoint(Joint::LeftKneeBend, 350))
        .unwrap();
    let posed = character_scene(editor.character()).unwrap();
    assert_eq!(
        part(&posed.parts, "Skin palette").tints.as_ref(),
        Some(colors)
    );
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 7))
        .unwrap();
    let recolored = character_scene(editor.character()).unwrap();
    assert_eq!(
        part(&recolored.parts, "Skin palette").tints.as_ref(),
        Some(colors)
    );
}

#[test]
fn upper_lashes_are_tapered_attached_and_follow_eye_morph_and_pose() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let verify = |c: &Character| {
        let scene = character_scene(c).unwrap();
        let lids = part(&scene.parts, "Eyelid skin");
        let lashes = part(&scene.parts, "Upper lashes");
        assert_eq!(lashes.mesh.positions.len(), 2 * 21 * 7);
        assert_eq!(lashes.mesh.indices.len(), 2 * 21 * 30);
        for (strand, indices) in lashes.mesh.indices.as_chunks::<30>().0.iter().enumerate() {
            let mut edges = std::collections::BTreeMap::new();
            for &[a, b, c] in indices.as_chunks::<3>().0 {
                assert!(
                    [a, b, c]
                        .iter()
                        .all(|&i| (strand * 7..strand * 7 + 7).contains(&(i as usize)))
                );
                assert!(a != b && b != c && a != c);
                for edge in [(a, b), (b, c), (c, a)] {
                    *edges.entry(edge).or_insert(0) += 1;
                }
            }
            assert!(
                edges
                    .iter()
                    .all(|(&(a, b), &count)| count == 1 && edges.get(&(b, a)) == Some(&1))
            );
        }
        for (eye, (lid, lash)) in lids
            .mesh
            .positions
            .as_chunks::<245>()
            .0
            .iter()
            .zip(lashes.mesh.positions.as_chunks::<147>().0.iter())
            .enumerate()
        {
            for (j, strand) in lash.as_chunks::<7>().0.iter().enumerate() {
                let center: [f32; 3] =
                    std::array::from_fn(|k| (strand[0][k] + strand[1][k] + strand[2][k]) / 3.);
                let root = lid[2 + j];
                let error = center
                    .iter()
                    .zip(root)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(error < 0.00003, "eye {eye}, root {j}, error {error}");
                let radius = |ring: &[[f32; 3]]| {
                    ring[0]
                        .iter()
                        .zip(ring[1])
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f32>()
                        .sqrt()
                };
                assert!(radius(&strand[3..6]) < radius(&strand[0..3]) * 0.70);
                let length = strand[6]
                    .iter()
                    .zip(center)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!((0.002..0.007).contains(&length), "length {length}");
            }
        }
        assert!(
            lashes
                .mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001)
        );
        assert!(
            lashes
                .mesh
                .indices
                .iter()
                .all(|&i| (i as usize) < lashes.mesh.positions.len())
        );
        (lashes.mesh.positions.clone(), lashes.material.color)
    };
    let (neutral, color) = verify(editor.character());
    editor
        .apply(Command::SetMorph(Morph::EyeOpening, 1000))
        .unwrap();
    let (opened, _) = verify(editor.character());
    assert_ne!(opened, neutral);
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 350))
        .unwrap();
    let (posed, _) = verify(editor.character());
    assert_ne!(posed, opened);
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    let (recolored, new_color) = verify(editor.character());
    assert_eq!(recolored, posed);
    assert_ne!(new_color, color);
}

#[test]
fn eyebrows_use_original_individual_tapered_surface_strands() {
    let mut editor = Editor::default();
    let verify = |c: &Character| {
        let scene = character_scene(c).unwrap();
        let brow = part(&scene.parts, "Eyebrows");
        let skin = formwright_geometry::standing_body(c);
        assert_eq!(brow.mesh.positions.len(), 2 * 64 * 5);
        assert_eq!(brow.mesh.indices.len(), 2 * 64 * 9);
        for (i, strand) in brow.mesh.positions.as_chunks::<5>().0.iter().enumerate() {
            let side = if i < 64 { -1. } else { 1. };
            let root = (strand[0][0] + strand[1][0]) * 0.5;
            assert!((strand[4][0] - root) * side > 0.0003);
            let width =
                |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
            assert!(width(strand[2], strand[3]) < width(strand[0], strand[1]) * 0.8);
            // At the low-detail studio scale, the tapered ribbons must
            // have enough projected root area to avoid dotted eyebrows,
            // while still leaving separated tips.
            let root_width = width(strand[0], strand[1]);
            assert!(
                (0.00062..0.00085).contains(&root_width),
                "root width {root_width}"
            );

            for p in strand {
                let z = front_z(&skin, p[0], p[1]);
                assert!(
                    (0.0001..0.0009).contains(&(p[2] - z)),
                    "brow strand {i} sampled clearance {}",
                    p[2] - z
                );
            }
        }
        (brow.mesh.positions.clone(), brow.material.color)
    };
    let (neutral, color) = verify(editor.character());
    editor
        .apply(Command::SetMorph(Morph::BrowHeight, 750))
        .unwrap();
    let (raised, _) = verify(editor.character());
    assert_ne!(raised, neutral);
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    let (recolored, new_color) = verify(editor.character());
    assert_eq!(raised, recolored);
    assert_ne!(color, new_color);
}

#[test]
fn lip_fullness_changes_upper_and_lower_volume_not_mouth_width() {
    let mut e = Editor::default();
    let neutral = character_scene(e.character()).unwrap();
    let span = |scene: &formwright_geometry::Scene| {
        let lips = part(&scene.parts, "Lips");
        let centre = lips.mesh.positions.iter().filter(|p| p[0].abs() < 0.001);
        let ymin = centre.clone().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let ymax = centre.map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        let x = lips
            .mesh
            .positions
            .iter()
            .map(|p| p[0].abs())
            .fold(0., f32::max);
        (ymin, ymax, x)
    };
    let n = span(&neutral);
    for (amount, sign) in [(-1000, -1.), (1000, 1.)] {
        e.apply(Command::SetMorph(Morph::LipFullness, amount))
            .unwrap();
        let current = character_scene(e.character()).unwrap();
        let v = span(&current);
        assert!(
            (n.0 - v.0) * sign > 0.001 && (v.1 - n.1) * sign > 0.0008,
            "{n:?} {v:?}"
        );
        assert_eq!(n.2, v.2);
        assert_eq!(
            part(&current.parts, "Eyebrows").mesh.positions,
            part(&neutral.parts, "Eyebrows").mesh.positions
        );
        assert_eq!(
            part(&current.parts, "Lip division")
                .mesh
                .positions
                .iter()
                .map(|p| [p[0], p[1]])
                .collect::<Vec<_>>(),
            part(&neutral.parts, "Lip division")
                .mesh
                .positions
                .iter()
                .map(|p| [p[0], p[1]])
                .collect::<Vec<_>>()
        );
    }
    e.apply(Command::SetMorph(Morph::LipFullness, 0)).unwrap();
    assert_eq!(
        character_glb(e.character()),
        character_glb(&Character::default())
    );
}

#[test]
fn vermilion_pigment_has_soft_outer_boundary_and_pose_stability() {
    use formwright_engine::Joint;
    let mut e = Editor::default();
    e.apply(Command::SetMorph(Morph::LipFullness, 900)).unwrap();
    let scene = character_scene(e.character()).unwrap();
    let lips = part(&scene.parts, "Lips");
    let base = part(&scene.parts, "Skin palette");
    let tints = lips
        .tints
        .as_ref()
        .expect("original lip pigment multipliers");
    assert_eq!(lips.material.color, base.material.color);
    assert_eq!(tints.len(), lips.mesh.positions.len());
    let rows = tints.as_chunks::<132>().0;
    assert_eq!(rows.len(), 2);
    for (upper, ribbon) in rows.iter().enumerate() {
        let center = &ribbon[16 * 4..17 * 4];
        let outer = if upper == 0 { 3 } else { 0 };
        let inner = if upper == 0 { 0 } else { 3 };
        assert!(
            center[outer][1] > 235 && center[outer][2] > 225,
            "outer {:?}",
            center[outer]
        );
        assert!(
            center[inner][1] < 200 && center[inner][2] < 210,
            "inner {:?}",
            center[inner]
        );
        assert!(center[outer][1] > center[inner][1] + 35);
        assert!(
            ribbon
                .iter()
                .all(|c| c[3] == 255 && c[0] >= 190 && c[1] >= 140 && c[2] >= 140)
        );
    }
    e.apply(Command::SetJoint(Joint::HeadYaw, 300)).unwrap();
    let posed = character_scene(e.character()).unwrap();
    assert_eq!(part(&posed.parts, "Lips").tints.as_ref(), Some(tints));
    e.apply(Command::SetAppearance(Appearance::Skin, 5))
        .unwrap();
    let recolored = character_scene(e.character()).unwrap();
    assert_eq!(part(&recolored.parts, "Lips").tints.as_ref(), Some(tints));
    assert_ne!(
        part(&recolored.parts, "Lips").material.color,
        lips.material.color
    );
}

#[test]
fn fingernail_pigment_is_local_to_ten_distal_dorsal_surfaces() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    for extreme in [false, true] {
        if extreme {
            for (m, v) in [
                (Morph::BodyMass, 1000),
                (Morph::ShoulderWidth, -1000),
                (Morph::LegLength, 1000),
            ] {
                editor.apply(Command::SetMorph(m, v)).unwrap();
            }
        }
        let skin_scene = character_scene(editor.character()).unwrap();
        let skin = part(&skin_scene.parts, "Skin palette");
        let body = formwright_geometry::standing_body(editor.character());
        let colors: std::collections::BTreeMap<_, _> = skin
            .mesh
            .positions
            .iter()
            .zip(skin.tints.as_ref().unwrap())
            .map(|(p, c)| (p.map(f32::to_bits), *c))
            .collect();
        let color = |p: [f32; 3]| colors[&p.map(f32::to_bits)];
        let mut count = 0;
        for (tip, p) in body.positions.iter().enumerate() {
            if body.uvs[tip][1] != 0.42 || p[1] < 0.3 || p[0].abs() < 0.15 {
                continue;
            }
            let start = (0..tip)
                .rev()
                .take_while(|&i| body.uvs[i][1] == 0.43)
                .last()
                .unwrap();
            let n = (tip - start) / 5;
            assert!(n >= 5 && start + 5 * n == tip);
            for row in [0, 3, 4] {
                let ring = &body.positions[start + row * n..start + (row + 1) * n];
                let dorsal = *ring.iter().min_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
                let palm = *ring.iter().max_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
                let d = color(dorsal);
                let v = color(palm);
                if row == 0 {
                    assert!(d[0] - d[1] < 20, "proximal ring tinted as nail");
                } else {
                    assert!(
                        d[0] - d[1] >= v[0] - v[1] + 17,
                        "digit {count} ring {row}: dorsal {d:?}, palm {v:?}"
                    );
                }
                assert!(v[0] - v[1] < 20, "palm colored as nail");
            }
            count += 1;
        }
        assert_eq!(count, 10);
        let tints = skin.tints.clone();
        editor
            .apply(Command::SetJoint(Joint::LeftFingerCurl, 400))
            .unwrap();
        editor
            .apply(Command::SetJoint(Joint::RightThumbCurl, 300))
            .unwrap();
        editor
            .apply(Command::SetAppearance(Appearance::Skin, 7))
            .unwrap();
        assert_eq!(
            part(
                &character_scene(editor.character()).unwrap().parts,
                "Skin palette"
            )
            .tints,
            tints
        );
        editor.reset_pose();
    }
}

#[test]
fn ten_original_nail_plates_are_closed_and_rigidly_attached_to_distal_digits() {
    use formwright_engine::Joint;
    let mut e = Editor::default();
    for extreme in [false, true] {
        if extreme {
            for (m, v) in [
                (Morph::BodyMass, 1000),
                (Morph::ShoulderWidth, -1000),
                (Morph::LegLength, 1000),
            ] {
                e.apply(Command::SetMorph(m, v)).unwrap();
            }
        }
        let scene = character_scene(e.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let nails = &part(&scene.parts, "Natural fingernail plates").mesh;
        assert_eq!(nails.positions.len(), 120);
        assert_eq!(nails.indices.len(), 600);
        let mut anchors = Vec::new();
        for (digit, vertices) in nails.positions.as_chunks::<12>().0.iter().enumerate() {
            let mut edges = std::collections::BTreeMap::new();
            let mut volume = 0.;
            for &[a, b, c] in nails.indices[digit * 60..(digit + 1) * 60]
                .as_chunks::<3>()
                .0
            {
                assert!(
                    [a, b, c]
                        .iter()
                        .all(|&i| (digit * 12..(digit + 1) * 12).contains(&(i as usize)))
                );
                for (a, b) in [(a, b), (b, c), (c, a)] {
                    let count = edges.entry((a.min(b), a.max(b))).or_insert((0, 0));
                    count.0 += 1;
                    count.1 += if a < b { 1 } else { -1 };
                }
                let [a, b, c] = [a, b, c].map(|i| nails.positions[i as usize]);
                let [a, b, c] =
                    [a, b, c].map(|p| std::array::from_fn::<_, 3, _>(|j| p[j] - vertices[0][j]));
                let cross = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                volume += a.iter().zip(cross).map(|(x, y)| x * y).sum::<f32>() / 6.;
            }
            assert!(
                volume > 1e-10,
                "digit {digit} closed positive volume {volume}"
            );
            assert!(edges.values().all(|v| *v == (2, 0)));
            for (i, p) in vertices[..6].iter().enumerate() {
                let n = nails.normals[digit * 12 + i];
                assert!(n[2] < 0. && (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-4);
                let source = skin
                    .positions
                    .iter()
                    .position(|q| {
                        (p[0] - q[0]).abs() < 1e-7
                            && (p[1] - q[1]).abs() < 1e-7
                            && (q[2] - p[2] - 0.00055).abs() < 1e-7
                    })
                    .expect("dorsal skin anchor");
                assert!((vertices[i + 6][2] - skin.positions[source][2] - 0.00012).abs() < 1e-7);
                anchors.push((digit * 12 + i, source));
            }
        }
        for j in [
            Joint::LeftFingerCurl,
            Joint::RightFingerCurl,
            Joint::LeftThumbCurl,
            Joint::RightThumbCurl,
        ] {
            e.apply(Command::SetJoint(j, 400)).unwrap();
        }
        let posed = character_scene(e.character()).unwrap();
        let np = &part(&posed.parts, "Natural fingernail plates")
            .mesh
            .positions;
        let sp = &part(&posed.parts, "Skin palette").mesh.positions;
        for (i, j) in anchors {
            let distance = |a: [f32; 3], b: [f32; 3]| {
                a.iter()
                    .zip(b)
                    .map(|(x, y)| (x - y).powi(2))
                    .sum::<f32>()
                    .sqrt()
            };
            assert!(
                distance(np[i], nails.positions[i]) > 0.003,
                "plate did not curl"
            );
            assert!(
                (distance(np[i], sp[j]) - 0.00055).abs() < 1e-6,
                "nail detached under curl"
            );
        }
        e.reset_pose();
    }
}

#[test]
fn toe_nails_are_closed_on_authored_toes_and_follow_ankle_pose() {
    use formwright_engine::Joint;
    let mut e = Editor::default();
    for extreme in [false, true] {
        if extreme {
            for (m, v) in [
                (Morph::BodyMass, 1000),
                (Morph::Height, -1000),
                (Morph::LegLength, 1000),
                (Morph::HipWidth, -1000),
            ] {
                e.apply(Command::SetMorph(m, v)).unwrap();
            }
        }
        let scene = character_scene(e.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let nails = &part(&scene.parts, "Natural toenail plates").mesh;
        assert_eq!(nails.positions.len(), 180);
        assert_eq!(nails.indices.len(), 960);
        let mut anchors = Vec::new();
        for (toe, verts) in nails.positions.as_chunks::<18>().0.iter().enumerate() {
            let mut edges = std::collections::BTreeMap::new();
            let mut volume = 0.;
            for &[a, b, c] in nails.indices[toe * 96..(toe + 1) * 96].as_chunks::<3>().0 {
                assert!(
                    [a, b, c]
                        .iter()
                        .all(|&i| (toe * 18..(toe + 1) * 18).contains(&(i as usize)))
                );
                for (a, b) in [(a, b), (b, c), (c, a)] {
                    let count = edges.entry((a.min(b), a.max(b))).or_insert((0, 0));
                    count.0 += 1;
                    count.1 += if a < b { 1 } else { -1 };
                }
                let [a, b, c] = [a, b, c].map(|i| {
                    std::array::from_fn::<_, 3, _>(|j| nails.positions[i as usize][j] - verts[0][j])
                });
                let cross = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                volume += a.iter().zip(cross).map(|(x, y)| x * y).sum::<f32>() / 6.;
            }
            assert!(volume > 1e-11, "toe {toe} volume {volume}");
            assert!(edges.values().all(|v| *v == (2, 0)));
            for (i, p) in verts[..9].iter().enumerate() {
                assert!(nails.normals[toe * 18 + i][1] > 0.);
                let source = skin
                    .positions
                    .iter()
                    .position(|q| {
                        (p[0] - q[0]).abs() < 1e-7
                            && (p[2] - q[2]).abs() < 1e-7
                            && (p[1] - q[1] - 0.00045).abs() < 1e-7
                    })
                    .expect("top of original toe");
                assert!((skin.positions[source][1] - verts[i + 9][1] - 0.00010).abs() < 1e-7);
                anchors.push((toe * 18 + i, source));
            }
        }
        e.apply(Command::SetJoint(Joint::LeftAnkleFlex, 300))
            .unwrap();
        let posed = character_scene(e.character()).unwrap();
        let p = &part(&posed.parts, "Natural toenail plates").mesh.positions;
        let s = &part(&posed.parts, "Skin palette").mesh.positions;
        assert_eq!(&p[90..], &nails.positions[90..]);
        assert!(
            p[..90]
                .iter()
                .zip(&nails.positions[..90])
                .any(|(a, b)| (a[1] - b[1]).abs() > 0.02)
        );
        for (i, j) in anchors {
            let d = p[i]
                .iter()
                .zip(s[j])
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
                .sqrt();
            assert!((d - 0.00045).abs() < 1e-6, "toe anchor {i} distance {d}");
        }
        e.apply(Command::SetJoint(Joint::LeftAnkleFlex, 0)).unwrap();
    }
}

#[test]
fn ear_concha_has_local_bilateral_bind_space_pigment() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = character_scene(editor.character()).unwrap();
    let skin = part(&neutral.parts, "Skin palette");
    let tints = skin.tints.as_ref().unwrap();
    let mut left = 0;
    let mut right = 0;
    let mut local = 0;
    for ((p, uv), color) in skin.mesh.positions.iter().zip(&skin.mesh.uvs).zip(tints) {
        if p[1] > 1.61 && p[1] < 1.69 && p[0].abs() > 0.06 && (p[2] + 0.015).abs() < 0.018 {
            if color[0] <= 246 {
                if p[0] < 0. {
                    left += 1;
                } else {
                    right += 1;
                }
            }
        } else {
            // Not a lighting gradient or a tint of nearby face/body surfaces.
            assert_eq!(color[0], 255, "unrelated vertex: {p:?} {uv:?}");
        }
        if color[0] < 255 {
            local += 1;
        }
    }
    assert!(left >= 2 && right >= 2, "left {left}, right {right}");
    assert!(local < 100, "too broad: {local}");
    for cmd in [
        Command::SetMorph(Morph::Height, 800),
        Command::SetMorph(Morph::HeadWidth, -700),
        Command::SetMorph(Morph::EarProjection, 1000),
        Command::SetMorph(Morph::LegLength, -900),
        Command::SetJoint(Joint::HeadYaw, 400),
        Command::SetAppearance(Appearance::Skin, 7),
    ] {
        editor.apply(cmd).unwrap();
    }
    let altered = character_scene(editor.character()).unwrap();
    let new = part(&altered.parts, "Skin palette");
    // Fitted body clipping can subdivide different triangles under extreme
    // shapes. Compare the authored ear atlas entries, not unrelated counts.
    let red_map = |part: &Part| {
        part.mesh
            .uvs
            .iter()
            .zip(part.tints.as_ref().unwrap())
            .filter(|(_, color)| color[0] < 255)
            .map(|(uv, color)| (uv.map(f32::to_bits), color[0]))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    assert_eq!(
        red_map(skin),
        red_map(new),
        "ear pigment stays attached through shape and pose changes"
    );
}

#[test]
fn signed_jaw_opening_creates_actual_front_skin_aperture_and_recessed_interior() {
    let mut editor = Editor::default();
    let closed = character_scene(editor.character()).unwrap();
    let closed_skin = &part(&closed.parts, "Skin palette").mesh;
    assert!(front_z(closed_skin, 0., 1.589) > 0.03);
    for opening in [500, 1000] {
        editor
            .apply(Command::SetMorph(Morph::JawOpening, opening))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let complete = formwright_geometry::standing_body(editor.character());
        let cavity = &part(&scene.parts, "Mouth interior").mesh;
        let y = 1.596 - 0.0075 * (f32::from(opening) / 1000.);
        let before = front_z(&complete, 0., y);
        let cut = front_z(skin, 0., y);
        let back = front_z(cavity, 0., y);
        assert!(cut < 0., "front skin obstructs aperture {cut}");
        assert!(
            back > 0.03 && back < before - 0.002,
            "recessed lining {back} vs {before}"
        );
        assert!(front_z(skin, 0.045, y) > 0.025, "unrelated cheek removed");
        let lip = &part(&scene.parts, "Lips").mesh;
        let half = lip.positions.len() / 2;
        assert!(
            lip.positions[half..]
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min)
                < closed
                    .parts
                    .iter()
                    .find(|p| p.material.name == "Lips")
                    .unwrap()
                    .mesh
                    .positions
                    .iter()
                    .map(|p| p[1])
                    .fold(f32::INFINITY, f32::min)
                    - 0.004
        );
    }
    editor
        .apply(Command::SetMorph(Morph::JawOpening, -1000))
        .unwrap();
    let pressed = character_scene(editor.character()).unwrap();
    assert!(
        pressed
            .parts
            .iter()
            .all(|p| p.material.name != "Mouth interior")
    );
    assert!(front_z(&part(&pressed.parts, "Skin palette").mesh, 0., 1.589) > 0.03);
    editor
        .apply(Command::SetMorph(Morph::JawOpening, 0))
        .unwrap();
    assert_eq!(
        formwright_geometry::character_glb(editor.character()),
        formwright_geometry::character_glb(&Character::default())
    );
}

#[test]
fn jaw_opening_combines_with_independent_face_extremes_and_head_pose() {
    use formwright_engine::Joint;
    for (width, expression, fullness, height) in [
        (-1000, -1000, 1000, -1000),
        (1000, -1000, -1000, 1000),
        (-1000, 1000, -1000, 1000),
        (1000, 1000, 1000, -1000),
    ] {
        let mut editor = Editor::default();
        for (m, v) in [
            (Morph::MouthWidth, width),
            (Morph::Smile, expression),
            (Morph::LipFullness, fullness),
            (Morph::Height, height),
            (Morph::JawWidth, width),
        ] {
            editor.apply(Command::SetMorph(m, v)).unwrap();
        }
        editor
            .apply(Command::SetJoint(Joint::HeadYaw, 300))
            .unwrap();
        for value in [-1000, 1, 100, 500, 1000] {
            editor
                .apply(Command::SetMorph(Morph::JawOpening, value))
                .unwrap();
            let scene =
                character_scene(editor.character()).expect("valid combined jaw and face edits");
            let name = if value > 0 {
                "Mouth interior"
            } else {
                "Lip division"
            };
            let lining = &part(&scene.parts, name).mesh;
            assert!(lining.positions.iter().flatten().all(|x| x.is_finite()));
            assert!(lining.normals.iter().flatten().all(|x| x.is_finite()));
            assert!(
                lining
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < lining.positions.len())
            );
        }
    }
}

#[test]
fn open_mouth_lips_cover_the_clipped_aperture_rim() {
    let mut editor = Editor::default();
    for opening in [500, 1000] {
        editor
            .apply(Command::SetMorph(Morph::JawOpening, opening))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let lips = &part(&scene.parts, "Lips").mesh;
        for x in [-0.018, -0.012, 0.012, 0.018] {
            let mut cut = Vec::new();
            let mut lip = Vec::new();
            for i in 0..=100 {
                let y = 1.574 + i as f32 * 0.00025;
                if front_z(skin, x, y) < 0. {
                    cut.push(y);
                }
                if front_z(lips, x, y) > 0.03 {
                    lip.push(y);
                }
            }
            assert!(cut.len() > 10 && lip.len() > 5);
            let nearest = |y: f32| {
                lip.iter()
                    .map(|v| (v - y).abs())
                    .fold(f32::INFINITY, f32::min)
            };
            let lower = nearest(cut[0]);
            let upper = nearest(*cut.last().unwrap());
            println!("x {x:.3}: lower {lower:.5}, upper {upper:.5}");
            assert!(
                lower <= 0.00075 && upper <= 0.00075,
                "bare skin band between lip and aperture"
            );
        }
    }
}

#[test]
fn opened_mouth_has_recessed_individual_dental_rows_and_tongue() {
    let mut editor = Editor::default();
    for opening in [0, -1000, 1000] {
        editor
            .apply(Command::SetMorph(Morph::JawOpening, opening))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let names = ["Upper teeth", "Lower teeth", "Tongue", "Gingiva"];
        if opening <= 0 {
            assert!(
                scene
                    .parts
                    .iter()
                    .all(|p| !names.contains(&p.material.name))
            );
            continue;
        }
        let skin = &part(&scene.parts, "Skin palette").mesh;
        let original_skin = formwright_geometry::standing_body(editor.character());
        let lining = &part(&scene.parts, "Mouth interior").mesh;
        for (name, x, y) in [
            ("Upper teeth", -0.0035, 1.593),
            ("Upper teeth", 0.0035, 1.593),
            ("Lower teeth", -0.0035, 1.582),
            ("Lower teeth", 0.0035, 1.582),
            ("Tongue", 0., 1.586),
        ] {
            let mesh = &part(&scene.parts, name).mesh;
            let z = front_z(mesh, x, y);
            let back = front_z(lining, x, y);
            let exterior = front_z(&original_skin, x, y);
            assert!(front_z(skin, x, y) < 0., "test ray not in aperture");
            assert!(
                z > back + 0.0002 && z < exterior - 0.0002,
                "{name}: oral surface depth {z} not inside {back}..{exterior}"
            );
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len())
            );
        }
        // The incisors on either side are distinct shapes: the center
        // separation must show the darker interior, not a white slab.
        for (name, y) in [("Upper teeth", 1.593), ("Lower teeth", 1.582)] {
            let mesh = &part(&scene.parts, name).mesh;
            assert!(front_z(mesh, 0., y).is_infinite());
        }
    }
}

#[test]
fn dental_crowns_and_tongue_are_closed_and_follow_head_pose() {
    use formwright_engine::Joint;
    use std::collections::BTreeMap;
    for amount in [1, 500, 1000] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetMorph(Morph::JawOpening, amount))
            .unwrap();
        editor
            .apply(Command::SetMorph(Morph::MouthWidth, -1000))
            .unwrap();
        editor.apply(Command::SetMorph(Morph::Smile, 1000)).unwrap();
        editor
            .apply(Command::SetMorph(Morph::Height, -1000))
            .unwrap();
        let bind = character_scene(editor.character()).unwrap();
        editor
            .apply(Command::SetJoint(Joint::HeadYaw, 300))
            .unwrap();
        let posed = character_scene(editor.character()).unwrap();
        for (name, count) in [
            ("Upper teeth", 6),
            ("Lower teeth", 6),
            ("Tongue", 1),
            ("Gingiva", 2),
        ] {
            let mesh = &part(&bind.parts, name).mesh;
            let other = &part(&posed.parts, name).mesh;
            assert_eq!(mesh.indices, other.indices);
            assert_ne!(mesh.positions, other.positions);
            assert_eq!(mesh.positions.len(), count * 87);
            assert_eq!(mesh.indices.len(), count * 480);
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.uvs.len());
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(other.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.normals.iter().chain(&other.normals).all(|n| (n
                    .iter()
                    .map(|v| v * v)
                    .sum::<f32>()
                    - 1.)
                    .abs()
                    < 1e-3)
            );
            // Weld the intentional UV seam and count the independent
            // sphere-topology crowns, with paired directed edges.
            let mut positions = BTreeMap::new();
            let mut edges = BTreeMap::<(usize, usize), (usize, i32)>::new();
            let ids: Vec<_> = mesh
                .positions
                .iter()
                .map(|p| {
                    let n = positions.len();
                    *positions.entry(p.map(f32::to_bits)).or_insert(n)
                })
                .collect();
            for tri in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|i| ids[i as usize]);
                assert!(a != b && b != c && c != a);
                for (a, b) in [(a, b), (b, c), (c, a)] {
                    let e = edges.entry((a.min(b), a.max(b))).or_default();
                    e.0 += 1;
                    e.1 += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|v| *v == (2, 0)));
            assert_eq!(
                positions.len() as i64 - edges.len() as i64 + (mesh.indices.len() / 3) as i64,
                2 * count as i64
            );
        }
    }
}

#[test]
fn oral_vertices_stay_inside_uncut_skin_with_extreme_proportions() {
    for (width, expression, height) in [(0, 0, 0), (-1000, -1000, -1000), (1000, 1000, 1000)] {
        let mut e = Editor::default();
        for (m, v) in [
            (Morph::MouthWidth, width),
            (Morph::JawWidth, width),
            (Morph::Smile, expression),
            (Morph::Height, height),
        ] {
            e.apply(Command::SetMorph(m, v)).unwrap();
        }
        for opening in [1, 500, 1000] {
            e.apply(Command::SetMorph(Morph::JawOpening, opening))
                .unwrap();
            let exterior = formwright_geometry::standing_body(e.character());
            let scene = character_scene(e.character()).unwrap();
            for name in ["Upper teeth", "Lower teeth", "Tongue", "Gingiva"] {
                let mesh = &part(&scene.parts, name).mesh;
                let bounds: [[f32; 2]; 2] = std::array::from_fn(|axis| {
                    mesh.positions
                        .iter()
                        .fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], p| {
                            [lo.min(p[axis]), hi.max(p[axis])]
                        })
                });
                // Exact projection filter: a triangle whose complete
                // x/y bounds miss the oral region cannot cover any ray.
                let mut patch = exterior.clone();
                patch.indices = exterior
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .filter(|tri| {
                        let points = tri.map(|i| exterior.positions[i as usize]);
                        bounds.iter().enumerate().all(|(axis, &[lo, hi])| {
                            points.iter().any(|p| p[axis] >= lo)
                                && points.iter().any(|p| p[axis] <= hi)
                        })
                    })
                    .flatten()
                    .copied()
                    .collect();
                let max_excess = mesh
                    .positions
                    .iter()
                    .map(|p| p[2] - front_z(&patch, p[0], p[1]))
                    .fold(f32::NEG_INFINITY, f32::max);
                println!("{width} {expression} {height} {opening} {name} {max_excess:.6}");
                assert!(
                    max_excess < -0.0001,
                    "oral surface protrudes from original skin"
                );
            }
        }
    }
}

#[test]
fn lips_have_soft_three_dimensional_relief_and_tapered_corners() {
    let scene = character_scene(&Character::default()).unwrap();
    let skin = formwright_geometry::standing_body(&Character::default());
    let lip = &part(&scene.parts, "Lips").mesh;
    let half = lip.positions.len() / 2;
    for (range, minimum) in [(0..half, 0.0015), (half..lip.positions.len(), 0.0018)] {
        let middle: Vec<_> = range.clone().filter(|&i| lip.uvs[i][0] == 0.5).collect();
        let offset = |i: usize| {
            let p = lip.positions[i];
            p[2] - front_z(&skin, p[0], p[1])
        };
        let ridge = middle
            .iter()
            .copied()
            .skip(1)
            .take(middle.len() - 2)
            .map(offset)
            .fold(f32::NEG_INFINITY, f32::max);
        let outer = offset(middle[0]).max(offset(*middle.last().unwrap()));
        println!("ridge {ridge:.6} boundary {outer:.6}");
        assert!(ridge >= minimum && outer <= 0.00075 && ridge > outer + 0.0008);
        assert!(
            range
                .clone()
                .filter(|&i| lip.uvs[i][0] == 0. || lip.uvs[i][0] == 1.)
                .all(|i| offset(i) < 0.0008)
        );
        assert!(
            range
                .clone()
                .all(|i| (lip.normals[i].iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-3)
        );
        assert_ne!(
            lip.normals[middle[1]],
            lip.normals[middle[middle.len() - 2]]
        );
    }
}

#[test]
fn preview_material_quantizes_linear_color_and_roughness_with_bounded_error() {
    let scene = character_scene(&Character::default()).unwrap();
    for part in &scene.parts {
        for i in 0..part.mesh.positions.len() {
            let material = part.preview_material(i);
            let tint = part.vertex_tint(i);
            for (k, encoded) in material.iter().enumerate() {
                let expected = if k == 3 {
                    part.material.roughness
                } else {
                    part.material.color[k] * f32::from(tint[k]) / 255.
                };
                assert!((f32::from(*encoded) / 65535. - expected).abs() <= 1. / 65535.);
            }
        }
    }
}

#[test]
fn eye_gaze_rotates_both_globes_without_moving_face_or_lids() {
    use formwright_engine::Joint;
    let mut e = Editor::default();
    let neutral = character_scene(e.character()).unwrap();
    for joint in [Joint::EyeYaw, Joint::EyePitch] {
        let before = neutral.clone();
        e.apply(Command::SetJoint(joint, 150)).unwrap();
        let after = character_scene(e.character()).unwrap();
        let is_globe = |n: &str| matches!(n, "Sclera" | "Iris" | "Pupil");
        for b in &before.parts {
            let a = part(&after.parts, b.material.name);
            assert_eq!(a.mesh.indices, b.mesh.indices);
            if is_globe(b.material.name) {
                assert_ne!(a.mesh.positions, b.mesh.positions);
                assert!(a.mesh.positions.iter().flatten().all(|v| v.is_finite()));
            } else {
                assert_eq!(a.mesh.positions, b.mesh.positions, "{}", b.material.name);
                assert_eq!(a.mesh.normals, b.mesh.normals, "{}", b.material.name);
            }
        }
        // Each pupil's +Z pole rotates about its actual bind-space
        // globe center without translating the eyeball.
        let a = &part(&before.parts, "Pupil").mesh;
        let b = &part(&after.parts, "Pupil").mesh;
        for i in [0, a.positions.len() / 2] {
            let p = a.positions[i];
            let q = b.positions[i];
            let center = [p[0], p[1], p[2] - 0.0125];
            let distance = (0..3)
                .map(|k| (q[k] - center[k]).powi(2))
                .sum::<f32>()
                .sqrt();
            assert!((distance - 0.0125).abs() < 1e-6);
            if joint == Joint::EyeYaw {
                assert!(q[0] > p[0] + 0.002);
            } else {
                assert!(q[1] > p[1] + 0.002);
            }
        }
        assert!(e.reset_pose());
        assert_eq!(
            character_scene(e.character()).unwrap().parts[3]
                .mesh
                .positions,
            neutral.parts[3].mesh.positions
        );
    }
}

#[test]
fn lid_closure_covers_pupils_and_keeps_globes_and_outer_lid_attached() {
    for amount in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        for m in [Morph::EyeSpacing, Morph::EyeOpening, Morph::HeadWidth] {
            editor.apply(Command::SetMorph(m, amount)).unwrap();
        }
        let open = character_scene(editor.character()).unwrap();
        let original = character_glb(editor.character()).unwrap();
        editor
            .apply(Command::SetMorph(Morph::LidClosure, 1000))
            .unwrap();
        let closed = character_scene(editor.character()).unwrap();
        let op = &part(&open.parts, "Pupil").mesh;
        let cp = &part(&closed.parts, "Pupil").mesh;
        assert_eq!(op.positions, cp.positions);
        let lids = &part(&closed.parts, "Eyelid skin").mesh;
        let open_lids = &part(&open.parts, "Eyelid skin").mesh;
        // The pupil poles and all anterior pupil vertices sit behind lid skin.
        for p in &cp.positions {
            assert!(
                front_z(lids, p[0], p[1]) >= p[2] + 0.00001,
                "uncovered pupil at {p:?}, shape {amount}"
            );
        }
        let stride = 49;
        let half = lids.positions.len() / 2;
        for side in 0..2 {
            let offset = side * half;
            assert_eq!(
                &lids.positions[offset + half - stride..offset + half],
                &open_lids.positions[offset + half - stride..offset + half]
            );
        }
        for name in ["Skin palette", "Sclera", "Iris"] {
            assert_eq!(
                part(&open.parts, name).mesh.positions,
                part(&closed.parts, name).mesh.positions
            );
        }
        assert_ne!(
            part(&open.parts, "Upper lashes").mesh.positions,
            part(&closed.parts, "Upper lashes").mesh.positions
        );
        editor
            .apply(Command::SetMorph(Morph::LidClosure, 0))
            .unwrap();
        assert_eq!(character_glb(editor.character()).unwrap(), original);
    }
}

#[test]
fn blink_moves_upper_lid_farther_and_closed_lids_cover_turned_eyes() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let open = character_scene(editor.character()).unwrap();
    for (value, sign) in [(-1000, -1.), (500, 1.), (1000, 1.)] {
        editor
            .apply(Command::SetMorph(Morph::LidClosure, value))
            .unwrap();
        let edited = character_scene(editor.character()).unwrap();
        let a = &part(&open.parts, "Eyelid skin").mesh.positions;
        let b = &part(&edited.parts, "Eyelid skin").mesh.positions;
        for offset in [0, a.len() / 2] {
            let upper = sign * (a[offset + 12][1] - b[offset + 12][1]);
            let lower = sign * (b[offset + 36][1] - a[offset + 36][1]);
            assert!(
                upper > 0. && lower > 0. && upper > lower,
                "movement at {value}: {upper}/{lower}"
            );
        }
    }
    for yaw in [-300, 300] {
        editor.apply(Command::SetJoint(Joint::EyeYaw, yaw)).unwrap();
        editor
            .apply(Command::SetJoint(Joint::EyePitch, 200))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let lid = &part(&scene.parts, "Eyelid skin").mesh;
        let skin = &part(&scene.parts, "Skin palette").mesh;
        for name in ["Iris", "Pupil"] {
            for p in &part(&scene.parts, name).mesh.positions {
                assert!(
                    front_z(lid, p[0], p[1]).max(front_z(skin, p[0], p[1])) >= p[2],
                    "{name} exposed {p:?}"
                );
            }
        }
    }
}

#[test]
fn almond_aperture_has_opposed_upper_and_lower_arc_bias() {
    for amount in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetMorph(Morph::EyeOpening, amount))
            .unwrap();
        editor
            .apply(Command::SetMorph(Morph::EyeSpacing, amount))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let lids = &part(&scene.parts, "Eyelid skin").mesh.positions;
        for eye in lids.chunks_exact(lids.len() / 2) {
            // Subtract the original tilted canthus line before comparing the
            // two halves of each arc.
            let y = |i: usize| {
                let t = (eye[i][0] - eye[24][0]) / (eye[0][0] - eye[24][0]);
                eye[i][1] - (eye[24][1] + t * (eye[0][1] - eye[24][1]))
            };
            let (upper_medial, upper_lateral, lower_medial, lower_lateral) = if eye[0][0] > 0. {
                (16, 8, 32, 40)
            } else {
                (8, 16, 40, 32)
            };
            let upper_bias = y(upper_medial) - y(upper_lateral);
            let lower_bias = y(lower_medial) - y(lower_lateral);
            eprintln!(
                "opening={amount}, upper medial {upper_bias:.6}, lower lateral {lower_bias:.6}"
            );
            assert!(upper_bias > 0.0006 && lower_bias > 0.0005);
        }
    }
}

#[test]
fn sclera_has_original_limbal_and_peripheral_tint_without_moving_with_pose() {
    use formwright_engine::Joint;
    use std::f32::consts::PI;
    let mut editor = Editor::default();
    let neutral = character_scene(editor.character()).unwrap();
    let sclera = part(&neutral.parts, "Sclera");
    assert!(sclera.material.has_vertex_tint());
    let tint = |u, theta| sclera.material.vertex_tint([u, theta / PI]);
    let rim = tint(0.25, 0.52);
    let middle = tint(0.25, 0.80);
    let outer = tint(0.25, 1.18);
    eprintln!("rim {rim:?}, mid {middle:?}, periphery {outer:?}");
    assert!(rim[0] < middle[0] && outer[1] < middle[1] && outer[2] < middle[2]);
    assert!(outer[0] > outer[1] && outer[1] > outer[2]);
    for theta in [0.52, 0.8, 1.18, 1.6, PI] {
        assert_eq!(tint(0., theta), tint(1., theta));
        assert!(tint(0.2, theta)[..3].iter().all(|&v| v >= 220));
    }
    let colors: Vec<_> = (0..sclera.mesh.positions.len())
        .map(|i| sclera.vertex_tint(i))
        .collect();
    assert!(colors.iter().all(|t| t[3] == 255));
    editor
        .apply(Command::SetAppearance(Appearance::Eyes, 4))
        .unwrap();
    editor.apply(Command::SetJoint(Joint::EyeYaw, 300)).unwrap();
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 300))
        .unwrap();
    let posed = character_scene(editor.character()).unwrap();
    let other = part(&posed.parts, "Sclera");
    assert_ne!(sclera.mesh.positions, other.mesh.positions);
    assert_eq!(sclera.mesh.indices, other.mesh.indices);
    assert_eq!(sclera.mesh.uvs, other.mesh.uvs);
    assert_eq!(
        colors,
        (0..other.mesh.positions.len())
            .map(|i| other.vertex_tint(i))
            .collect::<Vec<_>>()
    );
}

#[test]
fn eyelid_fold_has_bounded_relief_without_moving_the_aperture_or_attachment() {
    for shape in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        for morph in [Morph::EyeOpening, Morph::EyeSpacing, Morph::HeadWidth] {
            editor.apply(Command::SetMorph(morph, shape)).unwrap();
        }
        for closure in [0, 1000, -1000] {
            editor
                .apply(Command::SetMorph(Morph::LidClosure, closure))
                .unwrap();
            let c = editor.character();
            let scene = character_scene(c).unwrap();
            let body = formwright_geometry::standing_body(c);
            let lid = &part(&scene.parts, "Eyelid skin").mesh;
            let pupil = &part(&scene.parts, "Pupil").mesh;
            let stride = 49;
            let eye_count = lid.positions.len() / 2;
            for (eye, globe) in lid
                .positions
                .chunks_exact(eye_count)
                .zip(pupil.positions.chunks_exact(pupil.positions.len() / 2))
            {
                let center = [globe[0][0], globe[0][1], globe[0][2] - 0.0125];
                let relief = |row: usize, col: usize| {
                    let [x, y, z] = eye[row * stride + col];
                    let t = row as f32 / 4.;
                    let skin = front_z(&body, x, y) + 0.00008 + 0.00022 * (1. - t);
                    let radial =
                        0.0125_f32.powi(2) - (x - center[0]).powi(2) - (y - center[1]).powi(2);
                    let base = if radial > 0. {
                        skin.max(center[2] + radial.sqrt() + 0.00045)
                    } else {
                        skin
                    };
                    z - base
                };
                let upper = relief(2, 12);
                let lower = relief(1, 36);
                eprintln!("shape {shape} closure {closure}: upper {upper:.6} lower {lower:.6}");
                assert!(upper > 0.00025 && upper < 0.00065 && lower > 0.00014 && lower < 0.0004);
                for row in [0, 4] {
                    for col in [0, 12, 24, 36, 48] {
                        assert!(relief(row, col).abs() < 0.000015);
                    }
                }
                for row in 1..4 {
                    for col in [0, 24, 48] {
                        assert!(relief(row, col).abs() < 0.000015);
                    }
                }
            }
        }
    }
}

#[test]
fn medial_lid_margin_is_warmer_than_temporal_edge_and_fades_into_skin() {
    for closure in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetMorph(Morph::LidClosure, closure))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let lids = part(&scene.parts, "Eyelid skin");
        let colors = lids.tints.as_ref().unwrap();
        let half = colors.len() / 2;
        for eye in 0..2 {
            let start = eye * half;
            let sample = |u: f32, v: f32| {
                let i = lids.mesh.uvs[start..start + half]
                    .iter()
                    .position(|uv| (uv[0] - u).abs() < 1e-6 && (uv[1] - v).abs() < 1e-6)
                    .unwrap();
                colors[start + i]
            };
            let (medial, temporal) = if eye == 0 { (0., 0.5) } else { (0.5, 0.) };
            let inner = sample(medial, 0.);
            let outer = sample(temporal, 0.);
            assert!(
                inner[1] + 12 <= outer[1] && inner[2] + 18 <= outer[2],
                "medial color should be warmer: {inner:?}, {outer:?}"
            );
            assert!((i32::from(inner[0]) - i32::from(outer[0])).abs() <= 5);
            assert!(sample(medial, 0.5)[1] > inner[1]);
            assert_eq!(sample(medial, 1.)[0], 255);
            assert_eq!(sample(0., 0.), sample(1., 0.));
        }
        assert!(
            colors
                .iter()
                .all(|c| c[3] == 255 && c[..3].iter().all(|&v| v >= 155))
        );
    }
}

#[test]
fn lower_lashes_are_shorter_downward_tapered_and_follow_the_lower_lid() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let verify = |c: &Character| {
        let scene = character_scene(c).unwrap();
        let lids = part(&scene.parts, "Eyelid skin");
        let lower = part(&scene.parts, "Lower lashes");
        assert_eq!(lower.mesh.positions.len(), 2 * 11 * 7);
        assert_eq!(lower.mesh.indices.len(), 2 * 11 * 30);
        for (lid, lashes) in lids
            .mesh
            .positions
            .as_chunks::<245>()
            .0
            .iter()
            .zip(lower.mesh.positions.as_chunks::<77>().0.iter())
        {
            for (j, strand) in lashes.as_chunks::<7>().0.iter().enumerate() {
                let root: [f32; 3] =
                    std::array::from_fn(|k| (strand[0][k] + strand[1][k] + strand[2][k]) / 3.);
                let rim = lid[26 + 2 * j];
                let error = (0..3)
                    .map(|k| (root[k] - rim[k]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(error < 0.00003, "lower root {j}: {error}");
                let length = (0..3)
                    .map(|k| (strand[6][k] - root[k]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(
                    (0.001..0.003).contains(&length),
                    "lower lash length {length}"
                );
                if c.joint(Joint::HeadYaw) == 0 {
                    assert!(strand[6][1] < root[1] - 0.00025);
                    assert!(strand[6][2] > root[2] + 0.0004);
                }
            }
        }
        for (strand, indices) in lower.mesh.indices.as_chunks::<30>().0.iter().enumerate() {
            let mut edges = std::collections::BTreeMap::new();
            for &[a, b, c] in indices.as_chunks::<3>().0 {
                assert!(
                    [a, b, c]
                        .iter()
                        .all(|&i| (strand * 7..strand * 7 + 7).contains(&(i as usize)))
                );
                assert!(a != b && b != c && a != c);
                for edge in [(a, b), (b, c), (c, a)] {
                    *edges.entry(edge).or_insert(0) += 1;
                }
            }
            assert!(
                edges
                    .iter()
                    .all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1))
            );
        }
        assert!(
            lower
                .mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 0.001)
        );
        (lower.mesh.positions.clone(), lower.material.color)
    };
    let (neutral, color) = verify(editor.character());
    for value in [-1000, 1000] {
        editor
            .apply(Command::SetMorph(Morph::LidClosure, value))
            .unwrap();
        let (changed, _) = verify(editor.character());
        assert_ne!(changed, neutral);
        assert!(formwright_geometry::expression_rigged_character_glb(editor.character()).is_some());
    }
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 350))
        .unwrap();
    let (posed, _) = verify(editor.character());
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    let (recolored, new_color) = verify(editor.character());
    assert_eq!(recolored, posed);
    assert_ne!(new_color, color);
}

#[test]
fn dental_rows_do_not_interpenetrate_at_small_or_wide_openings() {
    let mut editor = Editor::default();
    for height in [-1000, 0, 1000] {
        editor
            .apply(Command::SetMorph(Morph::Height, height))
            .unwrap();
        for smile in [-1000, 0, 1000] {
            editor
                .apply(Command::SetMorph(Morph::Smile, smile))
                .unwrap();
            for opening in [1, 100, 350, 600, 1000] {
                editor
                    .apply(Command::SetMorph(Morph::JawOpening, opening))
                    .unwrap();
                let scene = character_scene(editor.character()).unwrap();
                let upper = &part(&scene.parts, "Upper teeth").mesh;
                let lower = &part(&scene.parts, "Lower teeth").mesh;
                // Corresponding crowns share an x centre and never overlap
                // vertically; a slight closed contact clearance is enough.
                let (upper_crowns, upper_remainder) = upper.positions.as_chunks::<87>();
                let (lower_crowns, lower_remainder) = lower.positions.as_chunks::<87>();
                assert_eq!(upper_crowns.len(), 6);
                assert_eq!(lower_crowns.len(), 6);
                assert!(upper_remainder.is_empty() && lower_remainder.is_empty());
                for (u, l) in upper_crowns.iter().zip(lower_crowns) {
                    let upper_edge = u.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
                    let lower_edge = l.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
                    assert!(
                        upper_edge >= lower_edge,
                        "height={height} smile={smile} opening={opening}: crowns overlap by {} m",
                        lower_edge - upper_edge
                    );
                }
            }
        }
    }
}

#[test]
fn recessed_gingiva_supports_the_two_dental_rows_without_closed_mouth_geometry() {
    let mut editor = Editor::default();
    for value in [0, -1000, 1, 350, 1000] {
        editor
            .apply(Command::SetMorph(Morph::JawOpening, value))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let gingiva = scene
            .parts
            .iter()
            .find(|part| part.material.name == "Gingiva");
        if value <= 0 {
            assert!(gingiva.is_none());
            continue;
        }
        let gum = &gingiva
            .expect("visible oral anatomy needs gingiva behind the crowns")
            .mesh;
        assert_eq!(gum.positions.len(), 174);
        assert_eq!(gum.indices.len(), 960);
        let (rows, remaining) = gum.positions.as_chunks::<87>();
        assert_eq!(rows.len(), 2);
        assert!(remaining.is_empty());
        let upper_min = rows[0].iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
        let lower_max = rows[1]
            .iter()
            .map(|v| v[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(upper_min > lower_max);
        assert!(gum.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(
            gum.normals
                .iter()
                .all(|n| (n.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-3)
        );
        assert_eq!(gum.positions.len(), gum.normals.len());
        assert_eq!(gum.positions.len(), gum.uvs.len());
        // At a wide opening the central incisor gap exposes gum ahead
        // of the dark lining, below/above the two lip rims respectively.
        if value == 1000 {
            let lining = &part(&scene.parts, "Mouth interior").mesh;
            let original_skin = formwright_geometry::standing_body(editor.character());
            let cut_skin = &part(&scene.parts, "Skin palette").mesh;
            for y in [1.5955, 1.579] {
                let z = front_z(gum, 0., y);
                assert!(front_z(cut_skin, 0., y) < 0.);
                assert!(z > front_z(lining, 0., y) + 0.0002);
                assert!(z < front_z(&original_skin, 0., y) - 0.0002);
            }
        }
    }
}
