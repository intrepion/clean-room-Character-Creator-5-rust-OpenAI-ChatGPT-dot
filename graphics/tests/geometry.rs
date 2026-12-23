use formwright_engine::{Appearance, Character, Command, Editor, Morph};
use formwright_geometry::{Mesh, bust, glb};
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

#[test]
fn ear_helix_surrounds_a_recessed_concha_on_both_sides() {
    let mesh = bust(&Character::default());
    // Compare the lateral relief at the ear centre, upper/lower helix and
    // adjacent unraised cheek. Small windows follow the authored head profile.
    for sign in [-1., 1.] {
        let at = |y: f32, z: f32| -> f32 {
            mesh.positions
                .iter()
                .filter(|p| {
                    (p[1] - y).abs() < 0.004 && (p[2] - z).abs() < 0.007 && sign * p[0] > 0.
                })
                .map(|p| sign * p[0])
                .fold(0., f32::max)
        };
        let concha = at(1.650, -0.015);
        let helix_upper = at(1.672, -0.020);
        let helix_lower = at(1.628, -0.010);
        assert!(
            helix_upper > concha + 0.004,
            "upper helix {helix_upper} concha {concha}"
        );
        assert!(
            helix_lower > concha + 0.003,
            "lower helix {helix_lower} concha {concha}"
        );
        assert!(
            concha > at(1.650, 0.030),
            "ear relief must project outside cheek"
        );
    }
}

#[test]
fn ear_silhouette_is_smooth_between_adjacent_head_sections() {
    let mesh = bust(&Character::default());
    let silhouette: Vec<_> = mesh
        .positions
        .as_chunks::<97>()
        .0
        .iter()
        .filter(|r| (1.61..=1.69).contains(&r[0][1]))
        .map(|r| r.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max))
        .collect();
    let bend = silhouette
        .windows(3)
        .map(|v| (v[2] - 2. * v[1] + v[0]).abs())
        .fold(0., f32::max);
    assert!(bend < 0.0045, "ear silhouette has abrupt ridges: {bend}");
}

#[test]
fn paired_neck_tendons_interrupt_the_smooth_cylinder() {
    let mesh = bust(&Character::default());
    let ring = &mesh.positions[20 * 97..21 * 97];
    for sign in [-1isize, 1] {
        let z = |offset: isize| ring[(48 + sign * offset) as usize][2];
        let local_relief = z(9) - (z(5) + z(13)) * 0.5;
        assert!(
            local_relief > 0.0025,
            "paired neck relief only {local_relief}"
        );
    }
}

#[test]
fn nasal_base_has_two_local_recesses() {
    let mesh = bust(&Character::default());
    let ring = &mesh.positions[43 * 97..44 * 97];
    for sign in [-1isize, 1] {
        let z = |offset: isize| ring[(48 + sign * offset) as usize][2];
        let recess = (z(0) + z(4)) * 0.5 - z(2);
        assert!(recess > 0.002, "nasal base recess {recess}");
    }
}

#[test]
fn neutral_pinna_projection_stays_close_to_the_head_silhouette() {
    let mesh = bust(&Character::default());
    let side = mesh
        .positions
        .iter()
        .filter(|p| (1.61..=1.69).contains(&p[1]))
        .map(|p| p[0].abs())
        .fold(0., f32::max);
    assert!(side < 0.094, "ear-to-ear half breadth {side}");
}

#[test]
fn philtral_columns_surround_a_shallow_central_groove() {
    // Ring 41 passes through the concave area between nose and upper lip.
    // The original continuous atlas has its forward meridian at side 48.
    let mesh = bust(&Character::default());
    let row = &mesh.positions[41 * 97..42 * 97];
    let center = row[48][2];
    for sign in [-1isize, 1] {
        let ridge = row[(48 + sign) as usize][2];
        let outer = row[(48 + 3 * sign) as usize][2];
        assert!(ridge > center + 0.001, "ridge {ridge}, groove {center}");
        assert!(ridge > outer + 0.001, "ridge {ridge}, outer {outer}");
    }
}

#[test]
fn cheek_has_a_lateral_bony_prominence_and_soft_submalar_recess() {
    // The cross-sections span lower cheek, malar ridge and temple. At
    // both sides of the face, a subtle convex cheekbone must separate
    // the orbital rim from the lower cheek without a sharp edge.
    let mesh = bust(&Character::default());
    for sign in [-1isize, 1] {
        let z =
            |ring: usize, side: isize| mesh.positions[ring * 97 + (48 + sign * side) as usize][2];
        let high = z(46, 11) - (z(43, 11) + z(50, 11)) * 0.5;
        let low = (z(39, 11) + z(46, 11)) * 0.5 - z(42, 11);
        assert!(high > 0.003, "malar convexity {high}; recess {low}");
        assert!(low > 0.001, "submalar recess {low}");
    }
}

#[test]
fn body_fullness_changes_lower_cheek_not_bony_ridge_or_atlas() {
    let lean = bust(&modified(Morph::BodyMass, -1000));
    let full = bust(&modified(Morph::BodyMass, 1000));
    assert_eq!(lean.indices, full.indices);
    assert_eq!(lean.uvs, full.uvs);
    for sign in [-1isize, 1] {
        let dz = |ring: usize| {
            let i = ring * 97 + (48 + sign * 11) as usize;
            full.positions[i][2] - lean.positions[i][2]
        };
        assert!(dz(42) > 0.002, "soft cheek difference {}", dz(42));
        assert!(dz(42) > 3. * dz(48), "upper cheek change {}", dz(48));
    }
}

#[test]
fn lower_jaw_has_a_distinct_bilateral_angle_and_taper_under_it() {
    let mesh = bust(&Character::default());
    for sign in [-1isize, 1] {
        // Lateral/posterior jaw, not the midline chin. The angle projects
        // from the underlying profile toward both sides under the ears.
        let x = |r: usize| sign as f32 * mesh.positions[r * 97 + (48 + sign * 24) as usize][0];
        let angle = x(33) - (x(30) + x(36)) * 0.5;
        assert!(
            angle > 0.003,
            "mandibular angle {angle}; profile {} {} {}",
            x(30),
            x(33),
            x(36)
        );
        assert!(x(33) > x(29) + 0.008, "underjaw must taper into neck");
    }
}

#[test]
fn nasal_base_has_distinct_columella_and_lateral_alar_fold() {
    let mesh = bust(&Character::default());
    for sign in [-1isize, 1] {
        let z =
            |ring: usize, side: isize| mesh.positions[ring * 97 + (48 + sign * side) as usize][2];
        let columella = z(43, 0) - (z(42, 0) + z(44, 0)) * 0.5;
        let crease = (z(44, 3) + z(44, 5)) * 0.5 - z(44, 4);
        eprintln!("columella {columella} crease {crease}");
        eprintln!("43 {:?}", (0..7).map(|k| z(43, k)).collect::<Vec<_>>());
        eprintln!("44 {:?}", (0..7).map(|k| z(44, k)).collect::<Vec<_>>());
        assert!(columella > 0.0012, "midline underside relief {columella}");
        assert!(crease > 0.0012, "alar-to-cheek crease {crease}");
    }
}

#[test]
fn cheek_to_mouth_has_a_bilateral_soft_nasolabial_fold() {
    let neutral = bust(&Character::default());
    let smiling = bust(&modified(Morph::Smile, 1000));
    let frowning = bust(&modified(Morph::Smile, -1000));
    for sign in [-1isize, 1] {
        let depth = |mesh: &formwright_geometry::Mesh, ring: usize, side: isize| {
            let z = |s| mesh.positions[ring * 97 + (48 + sign * s) as usize][2];
            (z(side - 1) + z(side + 1)) * 0.5 - z(side)
        };
        // At the upper/lower ends the anatomical crease travels outward
        // from the nose toward the mouth corner, rather than a straight cut.
        let upper = depth(&neutral, 42, 5);
        let lower = depth(&neutral, 40, 7);
        let expressive = depth(&smiling, 41, 6);
        let relaxed = depth(&frowning, 41, 6);
        println!("upper {upper:.6} lower {lower:.6} smile {expressive:.6} frown {relaxed:.6}");
        assert!(
            upper > 0.0010 && lower > 0.0006,
            "paired fold must curve outwards"
        );
        assert!(
            expressive > relaxed + 0.0004,
            "smile deepens the cheek fold"
        );
    }
    assert_eq!(neutral.indices, smiling.indices);
    assert_eq!(neutral.uvs, smiling.uvs);
}

#[test]
fn cheek_fold_follows_nose_and_mouth_width() {
    for (field, ring, sides) in [(Morph::NoseWidth, 42, 3..9), (Morph::MouthWidth, 40, 5..10)] {
        let narrow = bust(&modified(field, -1000));
        let wide = bust(&modified(field, 1000));
        for sign in [-1isize, 1] {
            let peak = |mesh: &formwright_geometry::Mesh| {
                let z = |s| mesh.positions[ring * 97 + (48 + sign * s) as usize][2];
                sides
                    .clone()
                    .max_by(|&a, &b| {
                        let d = |s| (z(s - 1) + z(s + 1)) * 0.5 - z(s);
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap()
            };
            let a = peak(&narrow);
            let b = peak(&wide);
            println!("{field:?} {a} -> {b}");
            assert!(b > a);
        }
        assert_eq!(narrow.uvs, wide.uvs);
    }
}

#[test]
fn neck_width_changes_girth_without_moving_head_or_shoulders() {
    let neutral = bust(&Character::default());
    let narrow = bust(&modified(Morph::NeckWidth, -1000));
    let wide = bust(&modified(Morph::NeckWidth, 1000));
    let stride = 97;
    for ring in [0, 4, 8, 32, 40, 60, 72] {
        let r = ring * stride..(ring + 1) * stride;
        assert_eq!(neutral.positions[r.clone()], narrow.positions[r.clone()]);
        assert_eq!(neutral.positions[r.clone()], wide.positions[r]);
    }
    let girth = |m: &Mesh, ring: usize, axis: usize| {
        let r = &m.positions[ring * stride..(ring + 1) * stride];
        r.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max)
            - r.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min)
    };
    for axis in [0, 2] {
        let a = girth(&narrow, 20, axis);
        let b = girth(&neutral, 20, axis);
        let c = girth(&wide, 20, axis);
        assert!(b - a > 0.012 && c - b > 0.012, "girth {a}/{b}/{c}");
    }
    assert_eq!(narrow.indices, wide.indices);
    assert_eq!(narrow.uvs, wide.uvs);
    assert!(
        wide.positions
            .iter()
            .zip(&narrow.positions)
            .all(|(a, b)| a[1] == b[1])
    );
}

#[test]
fn neck_width_preserves_head_and_outfit_attachment_under_pose() {
    use formwright_engine::Joint;
    use formwright_geometry::character_scene;
    for outfit in [0, 1, 2] {
        let mut editor = Editor::default();
        for command in [
            Command::SetAppearance(Appearance::Outfit, outfit),
            Command::SetJoint(Joint::HeadYaw, 250),
            Command::SetMorph(Morph::BodyMass, 600),
            Command::SetMorph(Morph::Height, 400),
        ] {
            editor.apply(command).unwrap();
        }
        let before = character_scene(editor.character()).unwrap();
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, 1000))
            .unwrap();
        let wide = character_scene(editor.character()).unwrap();
        assert_eq!(before.parts.len(), wide.parts.len());
        for (a, b) in before.parts.iter().zip(&wide.parts) {
            assert_eq!(a.material.name, b.material.name);
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            if !["Skin palette", "Fitted top"].contains(&a.material.name) {
                assert_eq!(
                    a.mesh.positions, b.mesh.positions,
                    "changed unrelated {}",
                    a.material.name
                );
            }
            assert!(b.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        }
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, 0))
            .unwrap();
        assert_eq!(
            formwright_geometry::character_glb(editor.character()).unwrap(),
            {
                // Reconstruct the identical starting state independently.
                let mut start = Editor::default();
                for command in [
                    Command::SetAppearance(Appearance::Outfit, outfit),
                    Command::SetJoint(Joint::HeadYaw, 250),
                    Command::SetMorph(Morph::BodyMass, 600),
                    Command::SetMorph(Morph::Height, 400),
                ] {
                    start.apply(command).unwrap();
                }
                formwright_geometry::character_glb(start.character()).unwrap()
            }
        );
    }
}

#[test]
fn lower_orbit_has_a_tapered_bilateral_tear_trough() {
    let neutral = bust(&Character::default());
    let narrow = bust(&modified(Morph::EyeSpacing, -1000));
    let wide = bust(&modified(Morph::EyeSpacing, 1000));
    for sign in [-1isize, 1] {
        let depth = |mesh: &Mesh, ring: usize, side: isize| {
            let z = |s| mesh.positions[ring * 97 + (48 + sign * s) as usize][2];
            (z(side - 1) + z(side + 1)) * 0.5 - z(side)
        };
        let upper = depth(&neutral, 48, 7);
        let lower = depth(&neutral, 47, 8);
        eprintln!("trough {upper:.6} -> {lower:.6}");
        assert!(
            upper > 0.00065 && lower > 0.00045,
            "medial-to-lateral trough must descend"
        );
        // The orbital landmarks, not a fixed facial atlas column, govern its position.
        assert!(depth(&narrow, 48, 6) > depth(&wide, 48, 6) + 0.0004);
        assert!(depth(&wide, 48, 8) > depth(&narrow, 48, 8) + 0.0004);
    }
    assert_eq!(neutral.indices, wide.indices);
    assert_eq!(neutral.uvs, narrow.uvs);
}

#[test]
fn pinna_profile_has_a_compact_neutral_span_and_retains_authored_variation() {
    let side = |character: &Character| {
        let mesh = bust(character);
        mesh.positions
            .iter()
            .filter(|p| (1.61..=1.69).contains(&p[1]))
            .map(|p| p[0].abs())
            .fold(0., f32::max)
    };
    let neutral = side(&Character::default());
    assert!(
        (0.085..0.0895).contains(&neutral),
        "neutral pinna half breadth {neutral}"
    );
    let mut narrow = Editor::default();
    narrow
        .apply(Command::SetMorph(Morph::EarProjection, -1000))
        .unwrap();
    let mut broad = Editor::default();
    broad
        .apply(Command::SetMorph(Morph::EarProjection, 1000))
        .unwrap();
    let low = side(narrow.character());
    let high = side(broad.character());
    println!(
        "Pinna half-breadth: {:.3}/{:.3}/{:.3} mm",
        low * 1000.,
        neutral * 1000.,
        high * 1000.
    );
    assert!(neutral - low > 0.002);
    assert!(high - neutral > 0.002);
}

#[test]
fn nasion_has_a_soft_midline_recess_between_bridge_and_forehead() {
    for projection in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetMorph(Morph::NoseProjection, projection))
            .unwrap();
        let mesh = bust(editor.character());
        let at = |row: usize, side: usize| mesh.positions[row * 97 + side][2];
        let depression = |side| (at(52, side) + at(56, side)) * 0.5 - at(54, side);
        let central = depression(48);
        let off = (depression(42) + depression(54)) * 0.5;
        println!("projection {projection}: midline {central:.6}, lateral {off:.6}");
        assert!(
            central > 0.002,
            "nasion recess {central} at projection {projection}"
        );
        assert!(
            central > off + 0.0015,
            "midline recess {central} vs orbital transition {off}"
        );
    }
}

#[test]
fn lower_lip_and_chin_have_a_tapered_mentolabial_recess() {
    for depth in [-1000, 0, 1000] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetMorph(Morph::ChinDepth, depth))
            .unwrap();
        let mesh = bust(editor.character());
        let at = |row: usize, side: usize| mesh.positions[row * 97 + side][2];
        let depression = |side| (at(33, side) + at(37, side)) * 0.5 - at(35, side);
        let central = depression(48);
        let off = (depression(40) + depression(56)) * 0.5;
        println!("Chin {depth}: central {central:.6}, lateral {off:.6}");
        assert!(
            (0.0035..0.006).contains(&central),
            "lower lip to chin recess {central}"
        );
        assert!(
            central > off + 0.001,
            "central recess {central} vs lateral {off}"
        );
    }
}
