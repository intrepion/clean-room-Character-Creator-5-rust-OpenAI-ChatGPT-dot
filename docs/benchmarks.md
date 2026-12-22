# Reproducible geometry benchmarks

Run an uninstrumented locked release executable, not a development,
coverage or compilation timer:

```sh
cargo build --manifest-path graphics/Cargo.toml --locked --release --example benchmark_scene
python3 graphics/validation/benchmark_process.py graphics/target/release/examples/benchmark_scene target/scene-benchmark
```

Run on Linux when collecting process CPU and peak RSS; the Rust benchmark
itself also works on other supported systems. Use a new output directory.
Each fixture performs 10 warmup operations and 120 timed operations for
scene generation, static GLB export and rigged GLB export. The timer
excludes the destructor and filesystem publication, compilation,
framebuffer rendering, GPU synchronization and user input. CSV records
lower median and nearest-rank p95; fixture records contain canonical
fingerprints, vertex/triangle counts and GLB sizes. The process runner records
wall time, user and kernel CPU seconds, Linux per-child memory high-water
mark and actual benchmark executable size. These include warmups and
startup, not an isolated per-frame memory measurement. The optional
`--common` flag skips the hand-only fixture for comparisons with earlier
rigs. The stable fixture uses the same body morphs, colors and major joints
on both revisions. Geometry has no external Rust runtime dependencies.

The report-only GitHub workflow runs on main pushes or explicit dispatch,
using GitHub's shared Linux host; it uploads raw measurements without
setting a noisy hard threshold or altering existing merge requirements.
Do not compare timings across unlike hardware. For comparisons, build
both revisions, run serially, interleave them, preserve raw samples and
repeat at least three times. Do not mistake this for a measure of displayed
FPS or hardware GPU use. Desktop and browser startup/frame timing,
memory and physical GPU benchmarks are separate work.

## Initial Omarchy baseline: December 22, 2026

Apple M1 Pro ARM64, Linux 7.3.0-11-1-ARCH, Rust 1.100.1. Compared exact local tree 3e03d6c (15 joints) with 91035df (35 joints) using the same harness and common fixture. Three serial alternating rounds, 120 samples per operation per round. Median of batch medians and median of batch p95 values, milliseconds.

| Fixture / operation | 15-joint p50 / p95 | 35-joint p50 / p95 | p50 change |
|---|---:|---:|---:|
| neutral / scene | 2.569 / 2.639 | 2.602 / 2.656 | +1.3% |
| neutral / static_glb | 3.047 / 3.105 | 3.115 / 3.171 | +2.2% |
| neutral / rigged_glb | 3.488 / 3.560 | 3.788 / 3.852 | +8.6% |
| common / scene | 3.530 / 3.580 | 3.753 / 3.809 | +6.3% |
| common / static_glb | 4.067 / 4.129 | 4.242 / 4.311 | +4.3% |
| common / rigged_glb | 3.584 / 3.653 | 3.857 / 3.954 | +7.6% |

Equal-workload process measurements (median of three):

| Metric | 15 joints | 35 joints |
|---|---:|---:|
| wall_seconds | 2.679 | 2.821 |
| user_cpu_seconds | 2.530 | 2.660 |
| system_cpu_seconds | 0.069 | 0.075 |
| peak_rss_kib | 17488.000 | 17552.000 |
| binary_bytes | 713264.000 | 717016.000 |

Neutral/posed common fingerprints, vertex/triangle counts and static GLB lengths matched. The extra bones increase GLB metadata by approximately 3.8 KB; the benchmark binary grew about 3.7 KB. The full new hand workload is included separately in the raw report. These are local software measurements and not a cross-machine performance promise. [Raw results](evidence/scene-benchmark/) preserve all fixtures and process measures.
