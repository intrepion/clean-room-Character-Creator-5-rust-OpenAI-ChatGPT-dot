//! Uninstrumented release fixture: CPU rebuild/packing, no GPU frame claim.
use formwright_mobile::*;
use std::{hint::black_box, time::Instant};

fn main() {
    // SAFETY: all models and blobs are exclusively owned here.
    unsafe {
        let model = fw_new();
        for (kind, index, value) in [(0, 0, 350), (1, 0, 4), (2, 3, 450)] {
            assert_eq!(fw_set(model, kind, index, value), 1);
        }
        println!("operation,bytes,samples,median_ns,p95_ns");
        for (kind, name) in [(3, "preview"), (1, "static_glb")] {
            let blob = fw_export(model, kind);
            let bytes = fw_blob_len(blob);
            assert!(bytes > 0);
            fw_blob_free(blob);
            for _ in 0..10 {
                fw_blob_free(black_box(fw_export(model, kind)));
            }
            let mut samples = [0; 120];
            for value in &mut samples {
                let start = Instant::now();
                let blob = black_box(fw_export(model, kind));
                *value = start.elapsed().as_nanos();
                fw_blob_free(blob);
            }
            samples.sort_unstable();
            let median = samples[59];
            let p95 = samples[113];
            println!("{name},{bytes},120,{median},{p95}");
        }
        fw_free(model);
    }
}
