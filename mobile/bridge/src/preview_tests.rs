use super::*;

#[test]
fn limits_and_malformed_geometry() {
    for (vertices, indices) in [(0, 3), (3, 0), (1_000_001, 3), (3, 6_000_001)] {
        assert!(!within_limits(vertices, indices));
    }
    assert!(within_limits(1_000_000, 6_000_000));
    assert!(pack(&Scene { parts: vec![] }).is_none());
    let original = character_scene(&Character::default()).unwrap();
    let mut scene = original.clone();
    scene.parts[0].mesh.positions.clear();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices.clear();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.normals.pop();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.uvs.pop();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].tints.as_mut().unwrap().pop();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.indices.pop();
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.uvs[0][0] = f32::NAN;
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].material.color[0] = 1.1;
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].material.roughness = f32::NAN;
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].material.roughness = 1.1;
    assert!(pack(&scene).is_none());
    let mut scene = original.clone();
    scene.parts[0].mesh.positions[0][0] = f32::NAN;
    assert!(pack(&scene).is_none());
    let mut scene = original;
    scene.parts[0].mesh.indices[0] = u32::MAX;
    assert!(pack(&scene).is_none());
}
