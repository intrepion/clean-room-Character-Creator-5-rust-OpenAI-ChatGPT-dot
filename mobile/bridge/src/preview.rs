//! Versioned little-endian render packet for native Metal/OpenGL ES clients.
//! The app retains this immutable upload until a model edit succeeds.
use formwright_engine::Character;
use formwright_geometry::{Scene, character_scene};

const MAGIC: &[u8; 8] = b"FWVIEW01";
const HEADER: usize = 16;
const STRIDE: usize = 36;

fn within_limits(vertices: usize, indices: usize) -> bool {
    vertices > 0 && indices > 0 && vertices <= 1_000_000 && indices <= 6_000_000
}

pub(super) fn character_packet(character: &Character) -> Option<Vec<u8>> {
    pack(&character_scene(character)?)
}

pub(super) fn pack(scene: &Scene) -> Option<Vec<u8>> {
    let vertices: usize = scene
        .parts
        .iter()
        .map(|part| part.mesh.positions.len())
        .sum();
    let indices: usize = scene.parts.iter().map(|part| part.mesh.indices.len()).sum();
    if !within_limits(vertices, indices) {
        return None;
    }
    let mut packet = Vec::with_capacity(HEADER + vertices * STRIDE + indices * 4);
    packet.extend(MAGIC);
    packet.extend((vertices as u32).to_le_bytes());
    packet.extend((indices as u32).to_le_bytes());
    for part in &scene.parts {
        let mesh = &part.mesh;
        if mesh.positions.len() != mesh.normals.len()
            || mesh.positions.len() != mesh.uvs.len()
            || part
                .tints
                .as_ref()
                .is_some_and(|tints| tints.len() != mesh.positions.len())
            || !mesh.indices.len().is_multiple_of(3)
            || mesh.uvs.iter().flatten().any(|v| !v.is_finite())
            || !part.material.color.iter().all(|v| (0.0..=1.0).contains(v))
        {
            return None;
        }
        for (i, (position, normal)) in mesh.positions.iter().zip(&mesh.normals).enumerate() {
            let tint = part.vertex_tint(i);
            let color = std::array::from_fn::<_, 3, _>(|k| {
                part.material.color[k] * (f32::from(tint[k]) / 255.)
            });
            for value in position.iter().chain(normal).chain(&color) {
                if !value.is_finite() {
                    return None;
                }
                packet.extend(value.to_le_bytes());
            }
        }
    }
    let mut base = 0u32;
    for part in &scene.parts {
        for &index in &part.mesh.indices {
            if index as usize >= part.mesh.positions.len() {
                return None;
            }
            packet.extend((base + index).to_le_bytes());
        }
        base += part.mesh.positions.len() as u32;
    }
    Some(packet)
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
