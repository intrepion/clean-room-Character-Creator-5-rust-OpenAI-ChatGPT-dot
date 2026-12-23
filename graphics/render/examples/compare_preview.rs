//! Exact comparison with the production desktop packer. Reads a canonical
//! saved project and a native-language viewport packet; never modifies either.
use formwright_engine::Character;
use formwright_geometry::character_scene;
use formwright_render::prepare;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 2, "compare_preview PROJECT PACKET");
    let character = Character::decode(&std::fs::read(&args[0]).unwrap()).unwrap();
    let prepared = prepare(&character_scene(&character).unwrap()).unwrap();
    let packet = std::fs::read(&args[1]).unwrap();
    let vertices = prepared.vertices.len() / 32;
    let indices = prepared.index_count as usize;
    assert_eq!(packet.len(), 16 + vertices * 32 + indices * 4);
    assert_eq!(&packet[..8], b"FWVIEW02");
    assert_eq!(&packet[8..12], &(vertices as u32).to_le_bytes());
    assert_eq!(&packet[12..16], &(indices as u32).to_le_bytes());
    let packet_vertices = &packet[16..16 + vertices * 32];
    // Fail just as strictly as before, but don't dump megabytes of vertex bytes.
    assert!(
        packet_vertices == prepared.vertices,
        "desktop/mobile vertex bytes differ ({} bytes)",
        packet_vertices.len()
    );
    assert!(
        packet[16 + vertices * 32..] == prepared.indices,
        "desktop/mobile index bytes differ"
    );
    println!("Exact desktop match: {vertices} vertices, {indices} indices");
}
