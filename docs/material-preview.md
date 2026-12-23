# Compact material preview

The native wgpu and mobile Metal/GLES preview use a 32-byte vertex
with normalized 16-bit RGB and roughness, down from 36 bytes. Eye
materials retain their distinct roughness and show a restrained specular
highlight in the lit viewport. The original exported GLB material
properties, shape parameters, topology and project encoding are unchanged.
The internal mobile preview packet is version 2 (FWVIEW02, ABI 2); its
readers reject the older packet rather than guessing the layout.

![Native material preview before and after](evidence/material-preview.png)

The test-first preparation and offscreen fixtures verify quantization,
index correspondence, stable material values and brighter eye pixels
without unrelated geometry changes. The 512-pixel face close-up has 299
brighter eye pixels. This is a software-rendered comparison, not physical
GPU performance evidence.

Local geometry, renderer and mobile coverage floors passed.
Chromium passed both hosting paths (64 tests), native keyboard and
panel checks passed, and Swift/Kotlin host and software GLES checks
passed. All 78 prior browser project/GLB artifacts, 100 mobile
project/GLB/camera artifacts and 24 native project/GLB artifacts remained
byte-identical. Metal source is checked but physical iOS rendering is
not yet verified.

## Release CPU preparation benchmark

Run `cargo run --release --locked --manifest-path graphics/render/Cargo.toml --example benchmark_prepare`
on equivalent source revisions. The example creates each scene before
timing the vertex/index preparation and reports median and p95 of 240
samples. Three alternating old/new runs on Omarchy ARM64, with no
concurrent build, give median-of-run-medians:

| Scene | Old median | New median | Old p95 range | New p95 range |
| --- | ---: | ---: | ---: | ---: |
| Neutral | 778 µs | 611 µs | 803–831 µs | 638–676 µs |
| Jaw open | 810 µs | 635 µs | 836–842 µs | 662–666 µs |

Preparation is about 21.5–21.6% faster in this workload, not a measured
frame-rate gain. Vertex transfer is 11.1% smaller. The 26,120-vertex
jaw-open packet falls from 1,520,920 to 1,416,440 bytes, saving 104,480
bytes per packet. No additional dependencies were introduced.
