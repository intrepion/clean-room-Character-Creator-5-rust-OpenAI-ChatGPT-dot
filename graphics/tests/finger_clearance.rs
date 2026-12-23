//! Strict interior crossings of the authored hand and foot surfaces, excluding shared
//! vertices and contacts. This is not a general collision detector.
use formwright_engine::{Character, Command, Editor, Morph, ProportionPreset};
use formwright_geometry::{Mesh, standing_body};

type Point = [f64; 3];
type Triangle = [Point; 3];
fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: Point, b: Point) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}
fn cross(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}
fn edge_hits(src: Triangle, dst: Triangle) -> bool {
    let e1 = sub(dst[1], dst[0]);
    let e2 = sub(dst[2], dst[0]);
    (0..3).any(|i| {
        let direction = sub(src[(i + 1) % 3], src[i]);
        let h = cross(direction, e2);
        let det = dot(e1, h);
        if det.abs() <= 1e-15 {
            return false;
        }
        let s = sub(src[i], dst[0]);
        let u = dot(s, h) / det;
        let q = cross(s, e1);
        let v = dot(direction, q) / det;
        let t = dot(e2, q) / det;
        let eps = 1e-6;
        u > eps && v > eps && u + v < 1. - eps && t > eps && t < 1. - eps
    })
}
fn crossing(a: Triangle, b: Triangle) -> bool {
    let separated = (0..3).any(|i| {
        let bounds = |t: Triangle| {
            (
                t.map(|p| p[i]).into_iter().fold(f64::INFINITY, f64::min),
                t.map(|p| p[i])
                    .into_iter()
                    .fold(f64::NEG_INFINITY, f64::max),
            )
        };
        let (al, ah) = bounds(a);
        let (bl, bh) = bounds(b);
        ah < bl - 1e-8 || bh < al - 1e-8
    });
    !separated
        && !a
            .iter()
            .any(|p| b.iter().any(|q| sub(*p, *q).iter().all(|x| x.abs() < 1e-6)))
        && (edge_hits(a, b) || edge_hits(b, a))
}
fn hand_triangles(neutral: &Mesh, sign: f32) -> Vec<[u32; 3]> {
    neutral
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .copied()
        .filter(|t| {
            t.iter().all(|&i| {
                let p = neutral.positions[i as usize];
                p[0] * sign > 0.25 && (0.69..0.93).contains(&p[1])
            })
        })
        .collect()
}
fn check(c: &Character, neutral: &Mesh, hands: &[Vec<[u32; 3]>; 2], label: &str) {
    let mesh = standing_body(c);
    assert_eq!(mesh.indices, neutral.indices);
    assert_eq!(mesh.uvs, neutral.uvs);
    for (side, hand) in hands.iter().enumerate() {
        assert!(hand.len() > 100);
        let triangles: Vec<Triangle> = hand
            .iter()
            .map(|t| t.map(|i| mesh.positions[i as usize].map(f64::from)))
            .collect();
        for (i, a) in triangles.iter().enumerate() {
            for (j, b) in triangles.iter().enumerate().skip(i + 1) {
                assert!(
                    !crossing(*a, *b),
                    "{label}, side {side}: intersecting triangles {:?} and {:?}",
                    hand[i],
                    hand[j]
                );
            }
        }
    }
}
#[test]
fn digit_clearance_at_rest_across_proportions() {
    let neutral = standing_body(&Character::default());
    let hands = [hand_triangles(&neutral, -1.), hand_triangles(&neutral, 1.)];
    for preset in ProportionPreset::ALL {
        let mut e = Editor::default();
        e.apply_preset(preset);
        check(e.character(), &neutral, &hands, &format!("{preset:?}"));
    }
    for height in [-1000, 1000] {
        let mut e = Editor::default();
        for field in Morph::ALL {
            e.apply(Command::SetMorph(field, height)).unwrap();
        }
        check(
            e.character(),
            &neutral,
            &hands,
            &format!("all morphs {height}"),
        );
    }
    for mass in [-1000, 1000] {
        for arm in [-1000, 1000] {
            for shoulder in [-1000, 1000] {
                let mut e = Editor::default();
                for (field, value) in [
                    (Morph::BodyMass, mass),
                    (Morph::ArmLength, arm),
                    (Morph::ShoulderWidth, shoulder),
                ] {
                    e.apply(Command::SetMorph(field, value)).unwrap();
                }
                check(
                    e.character(),
                    &neutral,
                    &hands,
                    &format!("mass {mass}, arm {arm}, shoulder {shoulder}"),
                );
            }
        }
    }
}
#[test]
fn crossing_detector_distinguishes_strict_hit_from_contacts() {
    let a = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    assert!(crossing(
        a,
        [[0.25, 0.25, -1.], [0.25, 0.25, 1.], [0.75, 0.25, 1.]]
    ));
    assert!(!crossing(a, [[0.2, 0., 0.], [0.8, 0., 0.], [0.5, 0., 1.]]));
    assert!(!crossing(
        a,
        [[0., 0., 0.], [0.2, 0.2, -1.], [0.2, 0.2, 1.]]
    ));
    assert!(!crossing(
        a,
        [[0.25, 0.25, 0.], [0.75, 0.25, 0.], [0.25, 0.75, 0.]]
    ));
}

#[test]
fn toe_clearance_at_rest_across_proportions() {
    let neutral = standing_body(&Character::default());
    let feet = [-1., 1.].map(|sign| {
        neutral
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .copied()
            .filter(|t| {
                t.iter().all(|&i| {
                    let p = neutral.positions[i as usize];
                    p[0] * sign > 0.025 && p[1] < 0.12
                })
            })
            .collect::<Vec<_>>()
    });
    for preset in ProportionPreset::ALL {
        let mut e = Editor::default();
        e.apply_preset(preset);
        check(e.character(), &neutral, &feet, &format!("{preset:?}"));
    }
    for amount in [-1000, 1000] {
        let mut e = Editor::default();
        for field in Morph::ALL {
            e.apply(Command::SetMorph(field, amount)).unwrap();
        }
        check(
            e.character(),
            &neutral,
            &feet,
            &format!("all morphs {amount}"),
        );
    }
    for mass in [-1000, 1000] {
        for hip in [-1000, 1000] {
            for height in [-1000, 1000] {
                let mut e = Editor::default();
                for (field, value) in [
                    (Morph::BodyMass, mass),
                    (Morph::HipWidth, hip),
                    (Morph::Height, height),
                ] {
                    e.apply(Command::SetMorph(field, value)).unwrap();
                }
                check(
                    e.character(),
                    &neutral,
                    &feet,
                    &format!("mass {mass}, hip {hip}, height {height}"),
                );
            }
        }
    }
}

#[test]
fn elbow_surface_remains_clear_through_bend() {
    use formwright_engine::{Appearance, Joint};
    use formwright_geometry::character_scene;
    for outfit in 0..3 {
        for height in [0, 300] {
            for (side, joint) in [(-1., Joint::LeftElbowBend), (1., Joint::RightElbowBend)] {
                let mut e = Editor::default();
                e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                    .unwrap();
                e.apply(Command::SetMorph(Morph::Height, height)).unwrap();
                let neutral = character_scene(e.character()).unwrap();
                let neutral = &neutral.parts[0].mesh;
                let scale = 1. + 0.10 * f32::from(height) / 1000.;
                let band: Vec<_> = neutral
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .copied()
                    .filter(|t| {
                        t.iter().all(|&i| {
                            let p = neutral.positions[i as usize];
                            p[0] * side > 0.18 && (0.98..1.22).contains(&(p[1] / scale))
                        })
                    })
                    .collect();
                assert!(band.len() > 100);
                for angle in [300, 450, 600, 750, 950] {
                    e.apply(Command::SetJoint(joint, angle)).unwrap();
                    let scene = character_scene(e.character()).unwrap();
                    let posed = &scene.parts[0].mesh;
                    assert_eq!(neutral.indices, posed.indices);
                    let triangles: Vec<Triangle> = band
                        .iter()
                        .map(|t| t.map(|i| posed.positions[i as usize].map(f64::from)))
                        .collect();
                    for (i, a) in triangles.iter().enumerate() {
                        for (j, b) in triangles.iter().enumerate().skip(i + 1) {
                            assert!(
                                !crossing(*a, *b),
                                "outfit {outfit} {joint:?} height {height} angle {angle}, crossing {:?} {:?}",
                                band[i],
                                band[j]
                            );
                        }
                    }
                }
            }
        }
    }
}

fn check_shoulder_pose(model: &Editor, angles: &[i16], label: &str, ceilings: &[usize]) {
    let mut ceiling = ceilings.iter();
    use formwright_engine::Joint;
    use formwright_geometry::character_scene;
    for (side, shoulder, elbow) in [
        (-1., Joint::LeftArmRaise, Joint::LeftElbowBend),
        (1., Joint::RightArmRaise, Joint::RightElbowBend),
    ] {
        let mut e = Editor::new(model.character().clone());
        let neutral = character_scene(e.character()).unwrap();
        let neutral = &neutral.parts[0].mesh;
        let c = e.character();
        let height = 1. + 0.10 * f32::from(c.morph(Morph::Height)) / 1000.;
        let leg = 0.08 * f32::from(c.morph(Morph::LegLength)) / 1000.;
        let band_y = |y: f32| (y * (1. - leg / 0.88) + leg * 1.79 / 0.88) * height;
        let band: Vec<_> = neutral
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .copied()
            .filter(|t| {
                t.iter().all(|&i| {
                    let p = neutral.positions[i as usize];
                    p[0] * side > 0.05 && (band_y(1.18)..band_y(1.46)).contains(&p[1])
                })
            })
            .collect();
        assert!(band.len() > 100);
        for &angle in angles {
            e.apply(Command::SetJoint(shoulder, angle)).unwrap();
            e.apply(Command::SetJoint(elbow, 600)).unwrap();
            let scene = character_scene(e.character()).unwrap();
            let posed = &scene.parts[0].mesh;
            assert_eq!(neutral.indices, posed.indices);
            let triangles: Vec<Triangle> = band
                .iter()
                .map(|t| t.map(|i| posed.positions[i as usize].map(f64::from)))
                .collect();
            let mut count = 0;
            for (i, a) in triangles.iter().enumerate() {
                for b in triangles.iter().skip(i + 1) {
                    count += usize::from(crossing(*a, *b));
                }
            }
            let limit = *ceiling.next().expect("one ceiling per pose");
            assert!(
                count <= limit,
                "{label} {shoulder:?} angle {angle}: {count} strict pairs, limit {limit}"
            );
        }
    }
    assert_eq!(ceiling.next(), None);
}

#[test]
fn shoulder_pose_crossings_do_not_regress_through_raise() {
    use formwright_engine::Appearance;
    for outfit in 0..3 {
        let mut e = Editor::default();
        e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
            .unwrap();
        check_shoulder_pose(
            &e,
            &[450, 750],
            &format!("outfit {outfit}"),
            &[0, 20, 15, 19],
        );
    }
}

#[test]
fn shoulder_shape_extreme_crossings_do_not_regress() {
    // The existing shoulder deformation has known folds. Preserve its
    // measured per-case ceilings until a replacement fixes them.
    // Each set is left 45/75 degrees, then right 45/75 degrees.
    for (preset, limits) in ProportionPreset::ALL.into_iter().zip([
        [0, 20, 15, 19],
        [0, 15, 15, 19],
        [0, 18, 13, 23],
        [0, 22, 13, 19],
    ]) {
        let mut e = Editor::default();
        e.apply_preset(preset);
        check_shoulder_pose(&e, &[450, 750], &format!("{preset:?}"), &limits);
    }
    for (amount, girth, limits) in [
        (-1000, -1000, [4, 14, 13, 15]),
        (-1000, 1000, [20, 26, 29, 31]),
        (1000, -1000, [0, 13, 2, 19]),
        (1000, 1000, [0, 13, 2, 19]),
        (-875, -1000, [2, 15, 17, 16]),
        (-750, -1000, [2, 16, 12, 17]),
        (-550, -1000, [1, 17, 15, 17]),
        (-300, -1000, [0, 23, 15, 19]),
    ] {
        let mut e = Editor::default();
        for (field, value) in [
            (Morph::Height, amount),
            (Morph::ShoulderWidth, amount),
            (Morph::UpperArmGirth, girth),
        ] {
            e.apply(Command::SetMorph(field, value)).unwrap();
        }
        check_shoulder_pose(
            &e,
            &[450, 750],
            &format!("height/shoulder {amount}, girth {girth}"),
            &limits,
        );
    }
}

#[test]
fn fitted_top_does_not_cross_rest_underarm() {
    use formwright_engine::Appearance;
    use formwright_geometry::character_scene;
    for preset in ProportionPreset::ALL {
        for outfit in 0..Appearance::Outfit.count() {
            let mut e = Editor::default();
            e.apply_preset(preset);
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                .unwrap();
            let c = e.character();
            let height = 1. + 0.10 * f32::from(c.morph(Morph::Height)) / 1000.;
            let leg = 0.08 * f32::from(c.morph(Morph::LegLength)) / 1000.;
            let y = |v: f32| (v + leg * (1.79 - v) / 0.88) * height;
            let scene = character_scene(c).unwrap();
            let parts = [
                &scene.parts[0].mesh,
                &scene
                    .parts
                    .iter()
                    .find(|p| p.material.name == "Fitted top")
                    .unwrap()
                    .mesh,
            ];
            for side in [-1., 1.] {
                let triangles = parts.map(|mesh| {
                    mesh.indices
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .filter_map(|&t| {
                            let t = t.map(|i| mesh.positions[i as usize]);
                            t.iter()
                                .any(|p| {
                                    (0.10..0.22).contains(&(p[0] * side))
                                        && (y(1.18)..y(1.30)).contains(&p[1])
                                        && p[2].abs() < 0.065
                                })
                                .then(|| t.map(|p| p.map(f64::from)))
                        })
                        .collect::<Vec<Triangle>>()
                });
                assert!(triangles[0].len() > 100 && triangles[1].len() > 100);
                let count = triangles[0]
                    .iter()
                    .map(|a| triangles[1].iter().filter(|b| crossing(*a, **b)).count())
                    .sum::<usize>();
                assert_eq!(
                    count, 0,
                    "{preset:?} outfit {outfit} side {side}: rest underarm skin/top crossings"
                );
            }
        }
    }
}

fn check_knee_clearance(e: &Editor, label: &str) {
    use formwright_engine::Joint;
    use formwright_geometry::character_scene;
    let c = e.character();
    let height = 1. + 0.10 * f32::from(c.morph(Morph::Height)) / 1000.;
    let leg = 0.08 * f32::from(c.morph(Morph::LegLength)) / 1000.;
    let y = |v: f32| (v + leg * v / 0.91) * height;
    let neutral = character_scene(c).unwrap();
    for (side, hip, knee) in [
        (-1., Joint::LeftHipFlex, Joint::LeftKneeBend),
        (1., Joint::RightHipFlex, Joint::RightKneeBend),
    ] {
        let parts = [
            &neutral.parts[0].mesh,
            &neutral
                .parts
                .iter()
                .find(|p| p.material.name == "Fitted bottoms")
                .unwrap()
                .mesh,
        ];
        let band = parts.map(|mesh| {
            mesh.indices
                .as_chunks::<3>()
                .0
                .iter()
                .copied()
                .filter(|t| {
                    t.iter().any(|&i| {
                        let p = mesh.positions[i as usize];
                        p[0] * side > 0.035 && (y(0.43)..y(0.68)).contains(&p[1])
                    })
                })
                .collect::<Vec<_>>()
        });
        assert!(band[0].len() > 100 && band[1].len() > 100);
        let mut model = Editor::new(c.clone());
        model.apply(Command::SetJoint(hip, 300)).unwrap();
        for angle in [600, 950] {
            model.apply(Command::SetJoint(knee, angle)).unwrap();
            let scene = character_scene(model.character()).unwrap();
            let posed = [
                &scene.parts[0].mesh,
                &scene
                    .parts
                    .iter()
                    .find(|p| p.material.name == "Fitted bottoms")
                    .unwrap()
                    .mesh,
            ];
            let triangles = std::array::from_fn::<_, 2, _>(|i| {
                band[i]
                    .iter()
                    .map(|&t| t.map(|j| posed[i].positions[j as usize].map(f64::from)))
                    .collect::<Vec<Triangle>>()
            });
            let count = triangles[0]
                .iter()
                .map(|a| triangles[1].iter().filter(|b| crossing(*a, **b)).count())
                .sum::<usize>();
            assert_eq!(count, 0, "{label}, {knee:?} {angle}: skin/bottom crossings");
        }
    }
}

#[test]
fn fitted_bottoms_do_not_cross_bent_knees() {
    use formwright_engine::Appearance;
    for outfit in 0..Appearance::Outfit.count() {
        for height in [0, 300] {
            let mut e = Editor::default();
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                .unwrap();
            e.apply(Command::SetMorph(Morph::Height, height)).unwrap();
            check_knee_clearance(&e, &format!("outfit {outfit}, height {height}"));
        }
    }
}

#[test]
fn fitted_bottoms_clear_bent_knees_across_shapes() {
    for preset in ProportionPreset::ALL {
        let mut e = Editor::default();
        e.apply_preset(preset);
        check_knee_clearance(&e, &format!("{preset:?}"));
    }
    for height in [-1000, 1000] {
        for leg in [-1000, 1000] {
            let mut e = Editor::default();
            for (field, value) in [
                (Morph::Height, height),
                (Morph::LegLength, leg),
                (Morph::HipWidth, height),
                (Morph::ThighGirth, leg),
            ] {
                e.apply(Command::SetMorph(field, value)).unwrap();
            }
            check_knee_clearance(&e, &format!("height/hip {height}, leg/thigh {leg}"));
        }
    }
}

#[test]
fn fitted_bottoms_clear_intermediate_knee_shapes() {
    for height in [-750, -500, -250, 250, 500, 750] {
        for leg in [height, -height] {
            let mut e = Editor::default();
            for (field, value) in [
                (Morph::Height, height),
                (Morph::LegLength, leg),
                (Morph::HipWidth, height),
                (Morph::ThighGirth, leg),
            ] {
                e.apply(Command::SetMorph(field, value)).unwrap();
            }
            check_knee_clearance(
                &e,
                &format!("intermediate height/hip {height}, leg/thigh {leg}"),
            );
        }
    }
}
