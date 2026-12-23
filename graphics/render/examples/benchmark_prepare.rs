use formwright_engine::{Command, Editor, Morph};
use formwright_geometry::character_scene;
use formwright_render::prepare;
use std::{hint::black_box, time::Instant};
fn main() {
    let mut editor = Editor::default();
    println!("fixture,vertices,vertex_bytes,index_bytes,median_ns,p95_ns");
    for (name, opening) in [("neutral", 0), ("jaw-open", 1000)] {
        editor
            .apply(Command::SetMorph(Morph::JawOpening, opening))
            .unwrap();
        let scene = character_scene(editor.character()).unwrap();
        let count: usize = scene.parts.iter().map(|p| p.mesh.positions.len()).sum();
        let p = prepare(&scene).unwrap();
        let mut samples = [0u128; 240];
        for _ in 0..20 {
            black_box(prepare(&scene).unwrap());
        }
        for t in &mut samples {
            let tick = Instant::now();
            let result = black_box(prepare(black_box(&scene)).unwrap());
            *t = tick.elapsed().as_nanos();
            drop(result);
        }
        samples.sort_unstable();
        println!(
            "{name},{count},{},{},{},{}",
            p.vertices.len(),
            p.indices.len(),
            samples[119],
            samples[227]
        );
    }
}
