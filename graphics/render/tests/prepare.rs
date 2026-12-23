use formwright_engine::{Appearance, Character, Command, Editor};
use formwright_geometry::character_scene;
use formwright_render::{Camera, prepare};
#[test]
fn draw_vertices_and_indices_match_scene_and_change_with_material() {
    let scene = character_scene(&Character::default()).unwrap();
    let p = prepare(&scene).unwrap();
    let v: usize = scene.parts.iter().map(|p| p.mesh.positions.len()).sum();
    let i: usize = scene.parts.iter().map(|p| p.mesh.indices.len()).sum();
    assert_eq!(p.vertices.len(), v * 32);
    assert_eq!(p.indices.len(), i * 4);
    assert_eq!(p.index_count as usize, i);
    assert!(
        p.indices
            .as_chunks::<4>()
            .0
            .iter()
            .all(|v4| (u32::from_le_bytes(*v4) as usize) < v)
    );
    let mut e = Editor::default();
    e.apply(Command::SetAppearance(Appearance::Eyes, 1))
        .unwrap();
    let new = prepare(&character_scene(e.character()).unwrap()).unwrap();
    assert_eq!(p.indices, new.indices);
    assert!(p.vertices != new.vertices);
}
#[test]
fn camera_validates_and_bounds_aspect_and_distance() {
    let c = Camera::default();
    let a = c.uniform(640, 480).unwrap();
    assert!(a.iter().all(|x| x.is_finite()));
    assert!(c.uniform(0, 1).is_none());
    assert!(c.uniform(1, 0).is_none());
    let b = Camera {
        yaw: 1.,
        pitch: 100.,
        distance: -1.,
        ..c
    }
    .uniform(640, 480)
    .unwrap();
    assert_ne!(a, b);
    assert!(b.iter().all(|x| x.is_finite()));
    assert!(Camera { yaw: f32::NAN, ..c }.uniform(640, 480).is_none());
}

#[test]
fn malformed_scene_is_rejected_without_upload() {
    let empty = formwright_geometry::Scene { parts: vec![] };
    assert!(prepare(&empty).is_none());
    let original = character_scene(&Character::default()).unwrap();
    let mut scene = original.clone();
    scene.parts[0].mesh.positions.clear();
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices.clear();
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.normals.pop();
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices.pop();
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices[0] = u32::MAX;
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].material.color[0] = 1.1;
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.positions[0][0] = f32::NAN;
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    for p in &mut scene.parts {
        p.mesh.indices.clear();
    }
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices.resize(6_000_001, 0);
    assert!(prepare(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].material.color[0] = f32::NAN;
    assert!(prepare(&scene).is_none());
    let mut scene = original;
    scene.parts[0].mesh.positions.resize(1_000_001, [0.; 3]);
    assert!(prepare(&scene).is_none());
}

#[test]
fn hair_tint_matches_shared_export_multiplier_without_new_vertex_stride() {
    let scene = character_scene(&Character::default()).unwrap();
    let prepared = prepare(&scene).unwrap();
    let mut start = 0;
    for part in &scene.parts {
        for i in 0..part.mesh.uvs.len() {
            let tint = part.vertex_tint(i);
            let color = std::array::from_fn::<_, 3, _>(|k| {
                part.material.color[k] * (f32::from(tint[k]) / 255.)
            });
            let at = (start + i) * 32 + 24;
            let data = prepared.vertices[at..at + 8].as_chunks::<2>().0;
            for (k, encoded) in data.iter().enumerate() {
                let expected = if k == 3 {
                    part.material.roughness
                } else {
                    color[k]
                };
                assert!(
                    (f32::from(u16::from_le_bytes(*encoded)) / 65535. - expected).abs()
                        <= 1. / 65535.
                );
            }
        }
        start += part.mesh.positions.len();
    }
    let mut malformed = scene.clone();
    malformed.parts[0].mesh.uvs.pop();
    assert!(prepare(&malformed).is_none());
    let mut malformed = scene.clone();
    malformed.parts[0].tints.as_mut().unwrap().pop();
    assert!(prepare(&malformed).is_none());
    let mut malformed = scene;
    malformed.parts[0].mesh.uvs[0][0] = f32::NAN;
    assert!(prepare(&malformed).is_none());
}

#[test]
fn camera_supports_off_axis_center_and_rejects_nonfinite_targets() {
    let camera = Camera {
        target_x: -0.35,
        target_z: 0.21,
        ..Camera::default()
    };
    let u = camera.uniform(640, 480).unwrap();
    assert_eq!([u[8], u[9]], [-0.35, 0.21]);
    assert!(
        Camera {
            target_x: f32::NAN,
            ..camera
        }
        .uniform(640, 480)
        .is_none()
    );
    assert!(
        Camera {
            target_z: f32::INFINITY,
            ..camera
        }
        .uniform(640, 480)
        .is_none()
    );
}

#[test]
fn inspection_presets_follow_character_without_changing_camera_orientation() {
    use formwright_render::Inspection;
    let c = Character::default();
    let cam = Camera {
        yaw: 0.4,
        pitch: 0.3,
        ..Camera::default()
    };
    for (view, distance) in [
        (Inspection::Body, 3.4),
        (Inspection::Face, 0.95),
        (Inspection::LeftHand, 0.60),
        (Inspection::RightHand, 0.60),
        (Inspection::LeftFoot, 0.60),
        (Inspection::RightFoot, 0.60),
        (Inspection::LowerBody, 1.9),
    ] {
        assert_eq!(view.distance(), distance);
        let aimed = cam.aim(view, &c);
        assert_eq!(
            [aimed.target_x, aimed.target_y, aimed.target_z],
            view.target(&c)
        );
        assert_eq!(
            [aimed.yaw, aimed.pitch, aimed.distance],
            [cam.yaw, cam.pitch, cam.distance]
        );
    }
}

#[test]
fn projection_only_uses_the_reserved_camera_uniform_slot() {
    let perspective = Camera::default();
    let orthographic = Camera {
        orthographic: true,
        ..perspective
    };
    let a = perspective.uniform(640, 480).unwrap();
    let b = orthographic.uniform(640, 480).unwrap();
    assert_eq!(&a[..10], &b[..10]);
    assert_eq!(a[10], 0.);
    assert_eq!(b[10], 1.);
    assert_eq!(a[11], b[11]);
    assert!(orthographic.uniform(0, 480).is_none());
}

#[test]
fn preview_packs_roughness_without_growing_vertex_stride() {
    let mut scene = character_scene(&Character::default()).unwrap();
    scene.parts[0].material.roughness = 0.9;
    let matte = prepare(&scene).unwrap();
    scene.parts[0].material.roughness = 0.1;
    let glossy = prepare(&scene).unwrap();
    assert_ne!(
        matte.vertices, glossy.vertices,
        "roughness must reach preview shader"
    );
    let n: usize = scene.parts.iter().map(|p| p.mesh.positions.len()).sum();
    assert_eq!(glossy.vertices.len(), n * 32);
    assert_eq!(matte.indices, glossy.indices);
    let roughness = u16::from_le_bytes(glossy.vertices[30..32].try_into().unwrap());
    assert!((f32::from(roughness) / 65535. - 0.1).abs() <= 1. / 65535.);
    scene.parts[0].material.roughness = f32::NAN;
    assert!(prepare(&scene).is_none());
    scene.parts[0].material.roughness = 1.1;
    assert!(prepare(&scene).is_none());
}

#[test]
fn cardinal_orientations_use_exact_rotation_basis_across_platforms() {
    use formwright_render::Inspection;
    use std::f32::consts::{FRAC_PI_2, PI};
    let character = Character::default();
    let base = Camera {
        distance: 0.95,
        orthographic: true,
        ..Camera::default()
    }
    .aim(Inspection::Face, &character);
    for (yaw, expected) in [
        (0., [0., 1.]),
        (FRAC_PI_2, [1., 0.]),
        (PI, [0., -1.]),
        (3. * FRAC_PI_2, [-1., 0.]),
        (-FRAC_PI_2, [-1., 0.]),
        (-PI, [0., -1.]),
        (-3. * FRAC_PI_2, [1., 0.]),
    ] {
        let uniform = Camera { yaw, ..base }.uniform(384, 384).unwrap();
        assert_eq!(
            [uniform[0].to_bits(), uniform[1].to_bits()],
            expected.map(f32::to_bits)
        );
        assert_eq!(&uniform[2..], &base.uniform(384, 384).unwrap()[2..]);
    }
    let adjacent = FRAC_PI_2.next_up();
    let rotation = Camera {
        yaw: adjacent,
        ..base
    }
    .uniform(384, 384)
    .unwrap();
    let (s, c) = adjacent.sin_cos();
    assert_eq!(&rotation[..2], &[s, c]);
    assert_ne!(rotation[1], 0.);
}

#[test]
fn camera_packets_match_real_swift_and_kotlin_cardinal_fixtures() {
    use formwright_render::Inspection;
    use std::f32::consts::{FRAC_PI_2, PI};
    for (yaw, packet) in [
        (0., include_bytes!("fixtures/mobile-angle-front.camera")),
        (
            FRAC_PI_2,
            include_bytes!("fixtures/mobile-angle-left.camera"),
        ),
        (PI, include_bytes!("fixtures/mobile-angle-back.camera")),
        (
            3. * FRAC_PI_2,
            include_bytes!("fixtures/mobile-angle-right.camera"),
        ),
    ] {
        let camera = Camera {
            yaw,
            distance: 0.95,
            orthographic: true,
            ..Camera::default()
        }
        .aim(Inspection::Face, &Character::default());
        let bytes: Vec<u8> = camera
            .uniform(384, 384)
            .unwrap()
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        assert_eq!(bytes.as_slice(), packet);
    }
}

#[test]
fn studio_light_uses_only_the_last_camera_uniform_slot() {
    use formwright_render::StudioLight;
    let studio = Camera::default();
    let default = studio.uniform(640, 480).unwrap();
    assert_eq!(studio.light, StudioLight::Studio);
    assert_eq!(default[11], 0.);
    for (i, light) in StudioLight::ALL.into_iter().enumerate() {
        let camera = Camera { light, ..studio };
        let uniform = camera.uniform(640, 480).unwrap();
        assert_eq!(&uniform[..11], &default[..11]);
        assert_eq!(uniform[11], i as f32);
        assert_eq!(
            camera
                .aim(formwright_render::Inspection::Face, &Character::default())
                .light,
            light
        );
    }
    assert_eq!(StudioLight::Studio.next(), StudioLight::Soft);
    assert_eq!(StudioLight::Soft.next(), StudioLight::Raking);
    assert_eq!(StudioLight::Raking.next(), StudioLight::Studio);
}
