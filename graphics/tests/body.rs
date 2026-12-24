use formwright_engine::{Character, Command, Editor, Morph};
use formwright_geometry::{bust, standing_body};
use std::collections::BTreeMap;
fn validate(mesh: &formwright_geometry::Mesh) {
    let mut points = BTreeMap::new();
    let mut ids = Vec::new();
    assert_eq!(mesh.positions.len(), mesh.normals.len());
    assert_eq!(mesh.positions.len(), mesh.uvs.len());
    assert!(mesh.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
    for p in &mesh.positions {
        assert!(p.iter().all(|v| v.is_finite()));
        let count = points.len();
        ids.push(*points.entry(p.map(f32::to_bits)).or_insert(count));
    }
    let mut edges = BTreeMap::<(usize, usize), (usize, i32)>::new();
    let mut volume = 0.0;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [p, q, r] = t.map(|i| mesh.positions[i as usize]);
        let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        assert!(cross.iter().map(|x| x * x).sum::<f32>() > 1e-20);
        volume += p.iter().zip(cross).map(|(x, y)| x * y).sum::<f32>();
        let [a, b, c] = t.map(|i| ids[i as usize]);
        assert!(a != b && b != c && a != c);
        for (a, b) in [(a, b), (b, c), (c, a)] {
            let (key, s) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
            let e = edges.entry(key).or_default();
            e.0 += 1;
            e.1 += s;
        }
    }
    assert!(edges.values().all(|e| *e == (2, 0)));
    assert!(volume > 0.0);
    let mut adjacency = vec![Vec::new(); points.len()];
    for &(a, b) in edges.keys() {
        adjacency[a].push(b);
        adjacency[b].push(a);
    }
    let mut visited = vec![false; points.len()];
    let mut stack = vec![0];
    visited[0] = true;
    while let Some(a) = stack.pop() {
        for &b in &adjacency[a] {
            if !visited[b] {
                visited[b] = true;
                stack.push(b);
            }
        }
    }
    assert!(visited.iter().all(|b| *b));
    assert_eq!(
        points.len() as i64 - edges.len() as i64 + mesh.indices.len() as i64 / 3,
        2
    );
    assert!(
        mesh.normals
            .iter()
            .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 0.001)
    );
}
#[test]
fn lower_body_connects_hips_and_legs_to_bust() {
    let c = Character::default();
    let mesh = standing_body(&c);
    assert!(mesh.indices.len() > bust(&c).indices.len());
    assert!(mesh.positions.iter().any(|p| p[1] < 0.05 && p[0] < -0.04));
    assert!(mesh.positions.iter().any(|p| p[1] < 0.05 && p[0] > 0.04));
    validate(&mesh);
}
#[test]
fn body_controls_change_shape_while_preserving_connectivity() {
    let neutral = standing_body(&Character::default());
    for m in [
        Morph::WaistWidth,
        Morph::HipWidth,
        Morph::BodyMass,
        Morph::LegLength,
    ] {
        for v in [-1000, 1000] {
            let mut e = Editor::default();
            e.apply(Command::SetMorph(m, v)).unwrap();
            let other = standing_body(e.character());
            assert_eq!(other.indices, neutral.indices);
            assert!(
                other.positions != neutral.positions,
                "{m:?} did not alter geometry"
            );
            validate(&other);
        }
    }
}

#[test]
fn shoulder_junctions_connect_two_arms_and_hands() {
    let mesh = standing_body(&Character::default());
    for sign in [-1.0, 1.0] {
        assert!(
            mesh.positions
                .iter()
                .any(|p| sign * p[0] > 0.30 && (0.75..0.95).contains(&p[1]))
        );
    }
    validate(&mesh);
}

#[test]
fn body_glb_snapshot_changes_with_body_morphs() {
    let mut editor = Editor::default();
    let neutral = formwright_geometry::body_glb(editor.character());
    assert_eq!(&neutral[..4], b"glTF");
    assert_eq!(
        u32::from_le_bytes(neutral[8..12].try_into().unwrap()) as usize,
        neutral.len()
    );
    editor
        .apply(Command::SetMorph(Morph::LegLength, 750))
        .unwrap();
    let other = formwright_geometry::body_glb(editor.character());
    assert!(neutral != other);
}

#[test]
fn simultaneous_extreme_controls_keep_connected_finite_surface() {
    let neutral = standing_body(&Character::default());
    for value in [-1000, 1000] {
        let mut e = Editor::default();
        for field in Morph::ALL {
            e.apply(Command::SetMorph(field, value)).unwrap();
        }
        let mesh = standing_body(e.character());
        assert!(mesh.indices == neutral.indices);
        validate(&mesh);
    }
}

// A horizontal section in the lower digit band must intersect four separate
// fingers per hand, rather than a mitten. Count connected crossings by the
// exact indexed edges; the torso and legs are outside the lateral filter.
fn hand_sections(mesh: &formwright_geometry::Mesh, y: f32, sign: f32) -> usize {
    let mut graph = BTreeMap::<(u32, u32), Vec<(u32, u32)>>::new();
    for t in mesh.indices.as_chunks::<3>().0 {
        if !t
            .iter()
            .all(|&i| mesh.positions[i as usize][0] * sign > 0.24)
        {
            continue;
        }
        let mut crossed = Vec::new();
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if (mesh.positions[a as usize][1] < y) != (mesh.positions[b as usize][1] < y) {
                crossed.push((a.min(b), a.max(b)));
            }
        }
        if let [a, b] = crossed.as_slice() {
            graph.entry(*a).or_default().push(*b);
            graph.entry(*b).or_default().push(*a);
        }
    }
    let mut count = 0;
    while let Some((&start, _)) = graph.first_key_value() {
        count += 1;
        let mut pending = vec![start];
        while let Some(edge) = pending.pop() {
            if let Some(neighbors) = graph.remove(&edge) {
                pending.extend(neighbors);
            }
        }
    }
    count
}
#[test]
fn both_hands_have_four_distinct_finger_sections_and_a_thumb() {
    let mesh = standing_body(&Character::default());
    for sign in [-1., 1.] {
        assert_eq!(
            hand_sections(&mesh, 0.785, sign),
            4,
            "four separated fingers at {sign}"
        );
        assert_eq!(
            hand_sections(&mesh, 0.842, sign),
            2,
            "thumb separated from palm at {sign}"
        );
    }
    validate(&mesh);
}

#[test]
fn both_feet_have_five_connected_distinct_toes_above_floor() {
    let mesh = standing_body(&Character::default());
    for sign in [-1., 1.] {
        let mut graph = BTreeMap::<(u32, u32), Vec<(u32, u32)>>::new();
        for t in mesh.indices.as_chunks::<3>().0 {
            if !t.iter().all(|&i| {
                let p = mesh.positions[i as usize];
                p[0] * sign > 0.03 && p[1] < 0.10
            }) {
                continue;
            }
            let mut crossed = Vec::new();
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if (mesh.positions[a as usize][2] < 0.170)
                    != (mesh.positions[b as usize][2] < 0.170)
                {
                    crossed.push((a.min(b), a.max(b)));
                }
            }
            if let [a, b] = crossed.as_slice() {
                graph.entry(*a).or_default().push(*b);
                graph.entry(*b).or_default().push(*a);
            }
        }
        let mut count = 0;
        let mut intervals = Vec::new();
        while let Some((&start, _)) = graph.first_key_value() {
            count += 1;
            let mut pending = vec![start];
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            while let Some(edge) = pending.pop() {
                if let Some(neighbors) = graph.remove(&edge) {
                    let a = mesh.positions[edge.0 as usize];
                    let b = mesh.positions[edge.1 as usize];
                    let x = a[0] + (b[0] - a[0]) * (0.170 - a[2]) / (b[2] - a[2]);
                    lo = lo.min(x);
                    hi = hi.max(x);
                    pending.extend(neighbors);
                }
            }
            intervals.push((lo, hi));
        }
        assert_eq!(count, 5, "toe sections on side {sign}");
        intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in intervals.windows(2) {
            assert!(
                pair[1].0 - pair[0].1 > 0.0002,
                "overlapping toe sections {pair:?}"
            );
        }
    }
    assert!(
        mesh.positions.iter().all(|p| p[1] >= 0.),
        "toe penetrates floor"
    );
    validate(&mesh);
}

#[test]
fn neutral_torso_has_paired_chest_relief_and_a_lumbar_recess() {
    let mesh = standing_body(&Character::default());
    let z_at = |y: f32, x: f32, front: bool| {
        mesh.positions
            .iter()
            .filter(|p| (p[1] - y).abs() < 0.002 && (p[0] - x).abs() < 0.006)
            .map(|p| p[2] * if front { 1. } else { -1. })
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let sternum = z_at(1.245, 0., true);
    for sign in [-1., 1.] {
        let chest = z_at(1.245, sign * 0.048, true);
        assert!(
            chest > sternum + 0.001,
            "chest relief {chest} sternum {sternum}"
        );
    }
    let lumbar = z_at(1.110, 0., false);
    let upper = z_at(1.245, 0., false);
    assert!(
        upper - lumbar > 0.020,
        "lumbar recess {lumbar} upper {upper}"
    );
}

#[test]
fn upper_sternum_flows_into_clavicles_without_a_transverse_valley() {
    let mesh = standing_body(&Character::default());
    let mut front: Vec<_> = mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .filter(|(p, _)| p[0].abs() < 0.0001 && (1.31..1.391).contains(&p[1]) && p[2] > 0.0)
        .collect();
    front.sort_by(|(a, _), (b, _)| a[1].total_cmp(&b[1]));
    assert!(front.len() >= 5);
    for pair in front.windows(2) {
        let [(a, an), (b, bn)] = pair else {
            unreachable!()
        };
        assert!(b[2] - a[2] < 0.001, "upper chest valley: {a:?} to {b:?}");
        assert!(
            (an[1] - bn[1]).abs() < 0.40,
            "abrupt upper chest normal: {an:?} to {bn:?}"
        );
    }
    validate(&mesh);
}

#[test]
fn upper_arm_and_forearm_have_original_anterior_and_posterior_relief() {
    let mesh = standing_body(&Character::default());
    let bounds = |y: f32, sign: f32| {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for (p, uv) in mesh.positions.iter().zip(&mesh.uvs) {
            if (uv[1] - y / 1.8).abs() < 1e-6 && p[0] * sign > 0.17 {
                lo = lo.min(p[2]);
                hi = hi.max(p[2]);
            }
        }
        (lo, hi)
    };
    for sign in [-1., 1.] {
        let biceps = bounds(1.169, sign);
        let elbow = bounds(1.095, sign);
        let forearm = bounds(1.050, sign);
        assert!(biceps.1 > 0.041 && biceps.0 < -0.040, "{biceps:?}");
        assert!(elbow.1 < 0.029 && elbow.0 < -0.033, "{elbow:?}");
        assert!(forearm.1 > 0.032 && forearm.0 < -0.030, "{forearm:?}");
    }
    validate(&mesh);
}

#[test]
fn shoulder_junction_has_continuous_neighbour_normals() {
    let mesh = standing_body(&Character::default());
    let region = |p: [f32; 3]| (0.12..0.25).contains(&p[0].abs()) && (1.23..1.43).contains(&p[1]);
    let mut edges = std::collections::BTreeSet::new();
    for t in mesh.indices.as_chunks::<3>().0 {
        for i in 0..3 {
            let a = t[i] as usize;
            let b = t[(i + 1) % 3] as usize;
            if region(mesh.positions[a]) && region(mesh.positions[b]) {
                edges.insert((a.min(b), a.max(b)));
            }
        }
    }
    let mut dots: Vec<_> = edges
        .iter()
        .map(|&(a, b)| {
            mesh.normals[a]
                .iter()
                .zip(mesh.normals[b])
                .map(|(x, y)| x * y)
                .sum::<f32>()
        })
        .collect();
    dots.sort_by(f32::total_cmp);
    let bad = dots.iter().filter(|&&dot| dot < 0.5).count();
    eprintln!(
        "shoulder edges {} min {} below .5 {} p05 {}",
        dots.len(),
        dots[0],
        bad,
        dots[dots.len() / 20]
    );
    assert!(
        bad <= 46 && dots[dots.len() / 20] > 0.85,
        "sharp normal transitions around the shoulder: {bad}"
    );
    validate(&mesh);
}

#[test]
fn lower_limbs_have_bilateral_patellae_and_posterior_calf_bellies() {
    let mesh = standing_body(&Character::default());
    let bounds = |y: f32, sign: f32| {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for (p, uv) in mesh.positions.iter().zip(&mesh.uvs) {
            if (uv[1] - y / 1.8).abs() < 1e-6 && p[0] * sign > 0.01 {
                lo = lo.min(p[2]);
                hi = hi.max(p[2]);
            }
        }
        (lo, hi)
    };
    for side in [-1., 1.] {
        let knee = bounds(0.500, side);
        let lower_thigh = bounds(0.560, side);
        let calf = bounds(0.370, side);
        let ankle = bounds(0.170, side);
        assert!(
            knee.1 > lower_thigh.1 + 0.003,
            "anterior patella {knee:?}, lower thigh {lower_thigh:?}"
        );
        assert!(
            calf.0 < -0.071 && calf.0 < ankle.0 - 0.025,
            "posterior calf {calf:?}, ankle {ankle:?}"
        );
    }
    validate(&mesh);
}

#[test]
fn longer_arms_change_distal_reach_without_moving_legs_or_head() {
    let neutral = Character::default();
    let before = standing_body(&neutral);
    let mut e = Editor::default();
    for amount in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::ArmLength, amount))
            .unwrap();
        let after = standing_body(e.character());
        assert_eq!(before.indices, after.indices);
        assert_eq!(before.uvs, after.uvs);
        let mut moved = [0, 0];
        let mut wrist_shift = [0., 0.];
        for (p, q) in before.positions.iter().zip(&after.positions) {
            if p[1] < 0.35 || p[1] > 1.53 {
                assert_eq!(p, q);
            }
            if p[0].abs() > 0.30 && p[1] > 0.65 && p[1] < 0.86 {
                let side = usize::from(p[0] > 0.);
                moved[side] += 1;
                wrist_shift[side] += (p[1] - q[1]) * amount.signum() as f32;
            }
        }
        for side in 0..2 {
            assert!(moved[side] > 40);
            assert!(wrist_shift[side] / moved[side] as f32 > 0.035);
        }
    }
}

#[test]
fn chest_depth_changes_ribcage_not_head_waist_arms_or_leg_reach() {
    let before = standing_body(&Character::default());
    let mut e = Editor::default();
    for amount in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::ChestDepth, amount))
            .unwrap();
        let after = standing_body(e.character());
        assert_eq!(before.indices, after.indices);
        assert_eq!(before.uvs, after.uvs);
        let mut anterior = 0;
        let mut posterior = 0;
        for (a, b) in before.positions.iter().zip(&after.positions) {
            if a[1] >= 1.40 || a[1] < 1.06 || a[0].abs() > 0.19 {
                assert_eq!(a, b);
            }
            if a[1] > 1.17 && a[1] < 1.27 && a[0].abs() < 0.06 {
                let d = (b[2] - a[2]) * amount.signum() as f32;
                if a[2] > 0.075 && d > 0.010 {
                    anterior += 1
                }
                if a[2] < -0.075 && d < -0.010 {
                    posterior += 1
                }
            }
        }
        assert!(
            anterior > 12 && posterior > 12,
            "front/back independent depth {anterior}/{posterior}"
        );
    }
}

#[test]
fn neutral_toes_have_compact_rounded_distal_pads() {
    let mesh = standing_body(&Character::default());
    for sign in [-1., 1.] {
        let mut tips: Vec<_> = mesh
            .positions
            .iter()
            .zip(&mesh.uvs)
            .filter(|(p, uv)| p[1] < 0.1 && p[0] * sign > 0.03 && (uv[1] - 0.42).abs() < 1e-6)
            .map(|(p, _)| *p)
            .collect();
        tips.sort_by(|a, b| a[0].abs().total_cmp(&b[0].abs()));
        assert_eq!(tips.len(), 5);
        for (i, tip) in tips.iter().enumerate() {
            // Original authored forefoot begins around 0.14 m; the
            // toes should complete a compact, tapered adult foot.
            assert!(
                tip[2] < [0.197, 0.197, 0.190, 0.184, 0.178][i],
                "{i} tip {tip:?}"
            );
            assert!(tip[2] > 0.170);
            let (lo, hi) = mesh
                .positions
                .iter()
                .zip(&mesh.uvs)
                .filter(|(p, uv)| {
                    p[1] < 0.1
                        && (uv[1] - 0.43).abs() < 1e-6
                        && (p[0] - tip[0]).abs() < 0.0105
                        && p[2] > tip[2] - 0.0045
                        && p[2] < tip[2]
                })
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), (p, _)| {
                    (lo.min(p[0]), hi.max(p[0]))
                });
            assert!(
                hi - lo > [0.011, 0.009, 0.008, 0.007, 0.006][i],
                "toe {i} narrow distal pad {}",
                hi - lo
            );
        }
    }
    validate(&mesh);
}

#[test]
fn neutral_feet_have_a_medial_arch_between_heel_and_forefoot_pads() {
    let mesh = standing_body(&Character::default());
    // Measure the lowest vertical surface intersection at each plantar
    // landmark; this samples triangles rather than just authored vertices.
    let sole = |x: f32, z: f32| {
        let mut lowest = f32::INFINITY;
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| mesh.positions[i as usize]);
            let u = [b[0] - a[0], b[2] - a[2]];
            let v = [c[0] - a[0], c[2] - a[2]];
            let q = [x - a[0], z - a[2]];
            let det = u[0] * v[1] - u[1] * v[0];
            if det.abs() < 1e-10 {
                continue;
            }
            let s = (q[0] * v[1] - q[1] * v[0]) / det;
            let t = (u[0] * q[1] - u[1] * q[0]) / det;
            if s >= -1e-5 && t >= -1e-5 && s + t <= 1. + 1e-5 {
                lowest = lowest.min(a[1] + s * (b[1] - a[1]) + t * (c[1] - a[1]));
            }
        }
        lowest
    };
    for sign in [-1., 1.] {
        let medial = sole(sign * 0.080, 0.045);
        let lateral = sole(sign * 0.125, 0.045);
        let heel = sole(sign * 0.102, -0.033);
        let ball = sole(sign * 0.102, 0.112);
        assert!(medial > 0.028 && medial < 0.052, "medial {medial}");
        assert!(
            lateral < 0.023 && medial - lateral > 0.009,
            "lateral {lateral} / medial {medial}"
        );
        assert!(heel > 0.004 && heel < 0.014, "heel {heel}");
        assert!(ball > 0.004 && ball < 0.014, "ball {ball}");
        eprintln!(
            "sole {sign}: medial={medial:.5} lateral={lateral:.5} heel={heel:.5} ball={ball:.5}"
        );
    }
    validate(&mesh);
}

#[test]
fn shaped_plantar_surfaces_stay_closed_and_above_floor() {
    let neutral = standing_body(&Character::default());
    for value in [-1000, 1000] {
        let mut e = Editor::default();
        for morph in [
            Morph::BodyMass,
            Morph::HipWidth,
            Morph::LegLength,
            Morph::Height,
        ] {
            e.apply(Command::SetMorph(morph, value)).unwrap();
        }
        let body = standing_body(e.character());
        assert_eq!(body.indices, neutral.indices);
        assert_eq!(body.uvs, neutral.uvs);
        assert!(body.positions.iter().all(|p| p[1] >= 0.));
        validate(&body);
    }
}

#[test]
fn upper_arm_girth_changes_only_tapered_proximal_arm_rings() {
    let neutral = standing_body(&Character::default());
    let edit = |amount| {
        let mut e = Editor::default();
        e.apply(Command::SetMorph(Morph::UpperArmGirth, amount))
            .unwrap();
        standing_body(e.character())
    };
    let narrow = edit(-1000);
    let broad = edit(1000);
    let rings = [1.249f32 / 1.8, 1.169f32 / 1.8];
    for sign in [-1., 1.] {
        for v in rings {
            let size = |m: &formwright_geometry::Mesh| {
                let mut lo = f32::INFINITY;
                let mut hi = f32::NEG_INFINITY;
                let mut count = 0;
                for (p, uv) in m.positions.iter().zip(&m.uvs) {
                    if uv[1] == v && p[0] * sign > 0.12 {
                        lo = lo.min(p[2]);
                        hi = hi.max(p[2]);
                        count += 1;
                    }
                }
                assert_eq!(count, 38);
                hi - lo
            };
            let (a, b, c) = (size(&narrow), size(&neutral), size(&broad));
            eprintln!("ring {v}, girth depth {a:.6} / {b:.6} / {c:.6}");
            assert!(a < b * 0.86 && c > b * 1.14);
        }
    }
    for (i, (p, uv)) in neutral.positions.iter().zip(&neutral.uvs).enumerate() {
        if !rings.contains(&uv[1]) {
            assert_eq!(*p, narrow.positions[i], "unrelated point {i}");
            assert_eq!(*p, broad.positions[i], "unrelated point {i}");
        }
    }
    assert_eq!(neutral.indices, narrow.indices);
    assert_eq!(neutral.indices, broad.indices);
    assert_eq!(neutral.uvs, narrow.uvs);
    assert_eq!(neutral.uvs, broad.uvs);
    validate(&narrow);
    validate(&broad);
}

#[test]
fn upper_arm_girth_follows_fitted_sleeves_and_pose_without_moving_other_parts() {
    use formwright_engine::{Appearance, Joint};
    use formwright_geometry::character_scene;
    for outfit in [0, 1, 2] {
        let mut e = Editor::default();
        for c in [
            Command::SetAppearance(Appearance::Outfit, outfit),
            Command::SetMorph(Morph::Height, 350),
            Command::SetMorph(Morph::BodyMass, 400),
            Command::SetMorph(Morph::ArmLength, -300),
            Command::SetJoint(Joint::LeftArmRaise, 400),
            Command::SetJoint(Joint::RightElbowBend, 450),
        ] {
            e.apply(c).unwrap();
        }
        let a = character_scene(e.character()).unwrap();
        let original = formwright_geometry::character_glb(e.character()).unwrap();
        for value in [-1000, 1000] {
            e.apply(Command::SetMorph(Morph::UpperArmGirth, value))
                .unwrap();
            let b = character_scene(e.character()).unwrap();
            assert_eq!(a.parts.len(), b.parts.len());
            for (x, y) in a.parts.iter().zip(&b.parts) {
                assert_eq!(x.material.name, y.material.name);
                if x.material.name == "Skin palette"
                    || (x.material.name == "Fitted top" && outfit != 2)
                {
                    assert_ne!(x.mesh.positions, y.mesh.positions);
                } else if x.material.name != "Fitted top" {
                    assert_eq!(x.mesh.positions, y.mesh.positions, "{}", x.material.name);
                    assert_eq!(x.mesh.indices, y.mesh.indices);
                }
                assert!(y.mesh.positions.iter().flatten().all(|v| v.is_finite()));
            }
        }
        e.apply(Command::SetMorph(Morph::UpperArmGirth, 0)).unwrap();
        assert_eq!(
            formwright_geometry::character_glb(e.character()).unwrap(),
            original
        );
    }
}

#[test]
fn thigh_girth_changes_only_proximal_leg_shape_without_crossing_midline() {
    let neutral = standing_body(&Character::default());
    let edit = |amount| {
        let mut e = Editor::default();
        e.apply(Command::SetMorph(Morph::ThighGirth, amount))
            .unwrap();
        standing_body(e.character())
    };
    let narrow = edit(-1000);
    let broad = edit(1000);
    let v = 0.710f32 / 1.8;
    for sign in [-1., 1.] {
        let depth = |m: &formwright_geometry::Mesh| {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for (p, uv) in m.positions.iter().zip(&m.uvs) {
                if uv[1] == v && sign * p[0] > 0. {
                    lo = lo.min(p[2]);
                    hi = hi.max(p[2]);
                }
            }
            hi - lo
        };
        let (a, b, c) = (depth(&narrow), depth(&neutral), depth(&broad));
        assert!(a < b * 0.80 && c > b * 1.20, "{a} {b} {c}");
    }
    for (i, (p, uv)) in neutral.positions.iter().zip(&neutral.uvs).enumerate() {
        if !(0.560 / 1.8..0.840 / 1.8).contains(&uv[1]) {
            assert_eq!(*p, narrow.positions[i], "unrelated point {i}");
            assert_eq!(*p, broad.positions[i], "unrelated point {i}");
        } else if p[0] != 0. {
            assert_eq!(
                p[0].is_sign_positive(),
                broad.positions[i][0].is_sign_positive()
            );
            assert_eq!(p[1], broad.positions[i][1]);
        }
    }
    for m in [&narrow, &broad] {
        assert_eq!(neutral.indices, m.indices);
        assert_eq!(neutral.uvs, m.uvs);
        validate(m);
    }
}

#[test]
fn thigh_girth_follows_fitted_trousers_with_combined_body_and_pose_edits() {
    use formwright_engine::{Appearance, Joint};
    for outfit in [0, 1, 2] {
        let mut e = Editor::default();
        for cmd in [
            Command::SetAppearance(Appearance::Outfit, outfit),
            Command::SetMorph(Morph::BodyMass, 1000),
            Command::SetMorph(Morph::HipWidth, -1000),
            Command::SetMorph(Morph::LegLength, 400),
            Command::SetJoint(Joint::LeftHipAbduction, 200),
            Command::SetJoint(Joint::RightKneeBend, 450),
        ] {
            e.apply(cmd).unwrap();
        }
        let before = formwright_geometry::character_scene(e.character()).unwrap();
        let old_glb = formwright_geometry::character_glb(e.character()).unwrap();
        for amount in [-1000, 1000] {
            e.apply(Command::SetMorph(Morph::ThighGirth, amount))
                .unwrap();
            let after = formwright_geometry::character_scene(e.character()).unwrap();
            for (a, b) in before.parts.iter().zip(&after.parts) {
                assert_eq!(a.material.name, b.material.name);
                assert_eq!(a.mesh.indices, b.mesh.indices);
                if a.material.name == "Skin palette" || a.material.name == "Fitted bottoms" {
                    assert_ne!(a.mesh.positions, b.mesh.positions, "{}", a.material.name);
                } else {
                    assert_eq!(a.mesh.positions, b.mesh.positions, "{}", a.material.name);
                }
                assert!(b.mesh.positions.iter().flatten().all(|x| x.is_finite()));
            }
        }
        e.apply(Command::SetMorph(Morph::ThighGirth, 0)).unwrap();
        assert_eq!(
            formwright_geometry::character_glb(e.character()).unwrap(),
            old_glb
        );
    }
}

#[test]
fn thigh_girth_keeps_medial_clearance_at_combined_extreme_proportions() {
    let mut e = Editor::default();
    for hip in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::HipWidth, hip)).unwrap();
        for mass in [-1000, 1000] {
            e.apply(Command::SetMorph(Morph::BodyMass, mass)).unwrap();
            for length in [-1000, 1000] {
                e.apply(Command::SetMorph(Morph::LegLength, length))
                    .unwrap();
                e.apply(Command::SetMorph(Morph::ThighGirth, 0)).unwrap();
                let neutral = standing_body(e.character());
                for girth in [-1000, 1000] {
                    e.apply(Command::SetMorph(Morph::ThighGirth, girth))
                        .unwrap();
                    let edited = standing_body(e.character());
                    for (i, (a, uv)) in neutral.positions.iter().zip(&neutral.uvs).enumerate() {
                        if [0.79f32 / 1.8, 0.71 / 1.8, 0.63 / 1.8].contains(&uv[1]) {
                            let b = edited.positions[i];
                            assert!(
                                a[0] * b[0] > 0. && b[0].abs() > 0.004,
                                "hip={hip} mass={mass} length={length} girth={girth} point={b:?}"
                            );
                            assert_eq!(a[1], b[1]);
                        }
                    }
                    validate(&edited);
                }
            }
        }
    }
}

#[test]
fn tinted_body_cage_exports_original_skin_palette_and_vertex_colors() {
    use formwright_geometry::{body_glb, tinted_body_glb};
    let mut e = Editor::default();
    e.apply(Command::SetMorph(Morph::BodyMass, 400)).unwrap();
    e.apply(Command::SetAppearance(
        formwright_engine::Appearance::Skin,
        4,
    ))
    .unwrap();
    let original = body_glb(e.character());
    let tinted = tinted_body_glb(e.character());
    assert_eq!(&tinted[..4], b"glTF");
    let json_size = u32::from_le_bytes(tinted[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&tinted[20..20 + json_size]).unwrap();
    assert!(json.contains("Formwright original tinted body cage"));
    assert!(json.contains("COLOR_0"));
    assert!(json.contains("\"normalized\":true"));
    assert_ne!(original, tinted);
    assert_eq!(body_glb(e.character()), original);
    assert_eq!(tinted_body_glb(e.character()), tinted);
}

#[test]
fn palm_pads_add_local_depth_without_moving_wrist_or_digit_sockets() {
    let mesh = standing_body(&Character::default());
    for sign in [-1_f32, 1.] {
        let mut pads = [0_f32; 2];
        for (p, uv) in mesh.positions.iter().zip(&mesh.uvs) {
            for (row, cx, rx, rz) in [
                (0.890_f32, 0.335_f32, 0.027_f32, 0.017_f32),
                (0.872, 0.342, 0.032, 0.018),
            ] {
                if (uv[1] - row / 1.8).abs() > 1e-6 || sign * p[0] < 0.28 || sign * p[0] > 0.4 {
                    continue;
                }
                let c = (sign * p[0] - cx) / (0.93 * rx);
                if c.abs() > 1.001 {
                    continue;
                }
                let base = rz * (1. - c * c).max(0.).sqrt();
                let i = (uv[0] * 38.).round() as u32;
                if (2..=6).contains(&i) || p[2] < 0. {
                    assert!(
                        (p[2].abs() - base).abs() < 2e-5,
                        "socket/back moved: {sign} {i}"
                    );
                } else if (0.25..0.85).contains(&c.abs()) {
                    let pad = usize::from(c > 0.);
                    pads[pad] = pads[pad].max(p[2] - base);
                }
            }
        }
        assert!(
            pads.iter().all(|d| (0.001..0.004).contains(d)),
            "both palmar pads must rise locally: {sign} {pads:?}"
        );
    }
    validate(&mesh);
}
