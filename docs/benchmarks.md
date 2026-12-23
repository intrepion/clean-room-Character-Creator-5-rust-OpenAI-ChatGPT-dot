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

## Data-derived digit bounds

Same 35-joint fixture, three alternating serial rounds on the same host. The rig now avoids exact digit-map lookup for vertices outside the authored hand bounds. This does not change the weights: all five neutral, combined pose and hand-only GLBs (static and rigged where available) compared byte-for-byte with the preceding 35-joint implementation.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 2.569 / 2.612 | 2.588 / 2.646 | +0.7% |
| neutral / static_glb | 3.095 / 3.159 | 3.057 / 3.149 | -1.2% |
| neutral / rigged_glb | 3.779 / 3.854 | 3.606 / 3.700 | -4.6% |
| common / scene | 3.717 / 3.783 | 3.534 / 3.613 | -4.9% |
| common / static_glb | 4.231 / 4.294 | 4.027 / 4.118 | -4.8% |
| common / rigged_glb | 3.813 / 3.901 | 3.634 / 3.709 | -4.7% |
| hands / scene | 3.715 / 3.780 | 3.539 / 3.604 | -4.7% |
| hands / static_glb | 4.247 / 4.353 | 4.060 / 4.147 | -4.4% |
| hands / rigged_glb | 3.822 / 3.940 | 3.637 / 3.707 | -4.8% |

[Raw serial results](evidence/skin-lookup-benchmark/) include per-process CPU, memory, size and fixture hashes. No external runtime code or dependencies added.

## Original skin tone cost

Same host and benchmark harness, three alternating rounds against the hair-tint-only parent 69ce044. This change adds bound skin/lid color arrays, retaining the existing renderer vertex stride.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 2.687 / 2.745 | 2.800 / 2.856 | +4.2% |
| neutral / static_glb | 3.211 / 3.309 | 3.386 / 3.450 | +5.5% |
| neutral / rigged_glb | 3.776 / 3.856 | 3.895 / 3.950 | +3.1% |
| common / scene | 3.668 / 3.724 | 3.771 / 3.832 | +2.8% |
| common / static_glb | 4.286 / 4.353 | 4.355 / 4.416 | +1.6% |
| common / rigged_glb | 3.798 / 3.902 | 3.930 / 4.006 | +3.5% |
| hands / scene | 3.669 / 3.711 | 3.783 / 3.836 | +3.1% |
| hands / static_glb | 4.289 / 4.344 | 4.415 / 4.489 | +3.0% |
| hands / rigged_glb | 3.858 / 3.935 | 3.985 / 4.072 | +3.3% |

Neutral static and skinned GLBs grow ~48.3 KB for the new skin/lid attributes. [Raw results](evidence/skin-tone-benchmark/) include process CPU, RSS and binary size. This is the measured CPU-side cost of the diffuse color detail.

## Clipped neckline cost

Three serial alternating rounds on the same host; prior 6aa4d39 skin-tone revision vs smoothly clipped original neckline. Same deterministic fixture, with a slightly larger fitted top due to better shoulder coverage and shared clipped edge vertices.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 2.798 / 2.843 | 2.922 / 2.974 | +4.4% |
| neutral / static_glb | 3.374 / 3.447 | 3.524 / 3.595 | +4.4% |
| neutral / rigged_glb | 3.864 / 3.927 | 4.061 / 4.152 | +5.1% |
| common / scene | 3.778 / 3.824 | 3.904 / 3.962 | +3.3% |
| common / static_glb | 4.380 / 4.441 | 4.533 / 4.623 | +3.5% |
| common / rigged_glb | 3.950 / 4.025 | 4.096 / 4.176 | +3.7% |
| hands / scene | 3.778 / 3.826 | 3.907 / 3.958 | +3.4% |
| hands / static_glb | 4.361 / 4.435 | 4.508 / 4.588 | +3.4% |
| hands / rigged_glb | 3.944 / 4.013 | 4.107 / 4.202 | +4.1% |

[Raw results](evidence/neckline-benchmark/) include exact fixture fingerprint, geometry counts, output bytes and process metrics.

## Full garment hem and shared skin anchor cost

Three serial alternating rounds, cd56cd1 curved-neckline parent vs complete clipped hems with incident-skin subdivision. This preserves pose clearance but increases topology and processing.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 2.921 / 2.971 | 4.625 / 4.690 | +58.3% |
| neutral / static_glb | 3.522 / 3.603 | 5.210 / 5.273 | +47.9% |
| neutral / rigged_glb | 4.024 / 4.112 | 5.855 / 5.942 | +45.5% |
| common / scene | 3.912 / 3.966 | 5.637 / 5.706 | +44.1% |
| common / static_glb | 4.555 / 4.614 | 6.393 / 6.488 | +40.4% |
| common / rigged_glb | 4.122 / 4.186 | 5.820 / 5.955 | +41.2% |
| hands / scene | 3.860 / 3.938 | 5.645 / 5.703 | +46.2% |
| hands / static_glb | 4.529 / 4.626 | 6.380 / 6.448 | +40.9% |
| hands / rigged_glb | 4.150 / 4.215 | 5.907 / 5.980 | +42.3% |

[Raw results](evidence/garment-hems-benchmark/) include process metrics and exact fingerprints. The measured slowdown warrants follow-up optimization rather than relaxing the bend/anchor tests.

## Skip unaffected garment skin triangles

Three serial alternating rounds, 86909db shared skin anchor revision vs touched-vertex mask and no discarded index copy. Neutral static and rigged GLBs are byte-identical before/after; same fixtures, topology and rendering.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 4.643 / 4.735 | 3.576 / 3.671 | -23.0% |
| neutral / static_glb | 5.260 / 5.357 | 4.190 / 4.259 | -20.3% |
| neutral / rigged_glb | 5.941 / 6.010 | 4.865 / 4.941 | -18.1% |
| common / scene | 5.637 / 5.687 | 4.615 / 4.675 | -18.1% |
| common / static_glb | 6.363 / 6.478 | 5.343 / 5.424 | -16.0% |
| common / rigged_glb | 5.856 / 5.980 | 4.880 / 4.966 | -16.7% |
| hands / scene | 5.638 / 5.682 | 4.631 / 4.688 | -17.9% |
| hands / static_glb | 6.357 / 6.419 | 5.331 / 5.412 | -16.1% |
| hands / rigged_glb | 5.855 / 5.974 | 4.862 / 4.954 | -17.0% |

[Raw results](evidence/garment-hems-opt-benchmark/) preserve every measured fixture and process metric. All exact skin anchors and geometry remain intact.

## Broad torso relief

Three serial alternating release runs, original ear/mouth parent 6a1b1ae versus torso surface relief. No topology or dependency changes.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.810 / 3.871 | 3.794 / 3.866 | -0.4% |
| neutral / static_glb | 4.387 / 4.468 | 4.339 / 4.429 | -1.1% |
| neutral / rigged_glb | 5.014 / 5.096 | 5.049 / 5.111 | +0.7% |
| common / scene | 4.802 / 4.846 | 4.818 / 4.879 | +0.3% |
| common / static_glb | 5.550 / 5.654 | 5.523 / 5.629 | -0.5% |
| common / rigged_glb | 5.063 / 5.154 | 5.057 / 5.150 | -0.1% |
| hands / scene | 4.801 / 4.856 | 4.820 / 4.867 | +0.4% |
| hands / static_glb | 5.525 / 5.590 | 5.476 / 5.605 | -0.9% |
| hands / rigged_glb | 5.043 / 5.133 | 5.049 / 5.155 | +0.1% |

[Raw results](evidence/torso-relief-benchmark/) record deterministic fixtures and process metrics.

## Upper chest continuity

Three serial alternating release runs from a9ba36d parent versus continuous upper sternum fill.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.793 / 3.865 | 3.730 / 3.823 | -1.7% |
| neutral / static_glb | 4.344 / 4.428 | 4.429 / 4.517 | +2.0% |
| neutral / rigged_glb | 5.041 / 5.110 | 5.075 / 5.147 | +0.7% |
| common / scene | 4.815 / 4.864 | 4.813 / 4.868 | -0.0% |
| common / static_glb | 5.557 / 5.639 | 5.546 / 5.628 | -0.2% |
| common / rigged_glb | 5.079 / 5.151 | 5.083 / 5.169 | +0.1% |
| hands / scene | 4.829 / 4.877 | 4.820 / 4.881 | -0.2% |
| hands / static_glb | 5.523 / 5.622 | 5.538 / 5.616 | +0.3% |
| hands / rigged_glb | 5.046 / 5.152 | 5.070 / 5.143 | +0.5% |

[Raw results](evidence/upper-chest-benchmark/) record exact fixture fingerprints and process metrics.

## Short hair and temple contour

Three serial alternating release runs from 352608a parent versus the revised original scalp clipping.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.755 / 3.844 | 3.756 / 3.807 | +0.0% |
| neutral / static_glb | 4.376 / 4.454 | 4.355 / 4.473 | -0.5% |
| neutral / rigged_glb | 5.076 / 5.148 | 5.078 / 5.155 | +0.0% |
| common / scene | 4.812 / 4.861 | 4.784 / 4.841 | -0.6% |
| common / static_glb | 5.457 / 5.581 | 5.442 / 5.510 | -0.3% |
| common / rigged_glb | 5.078 / 5.144 | 4.981 / 5.068 | -1.9% |
| hands / scene | 4.798 / 4.856 | 4.784 / 4.833 | -0.3% |
| hands / static_glb | 5.544 / 5.631 | 5.457 / 5.501 | -1.6% |
| hands / rigged_glb | 5.062 / 5.144 | 4.976 / 5.026 | -1.7% |

[Raw measurements](evidence/hair-fringe-benchmark/) retain process and fixture evidence.

## Original iris radial shading

Three serial alternating release runs from 0fba94b versus vertex-tinted iris.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.820 / 3.897 | 3.764 / 3.856 | -1.5% |
| neutral / static_glb | 4.389 / 4.481 | 4.443 / 4.541 | +1.2% |
| neutral / rigged_glb | 5.095 / 5.167 | 5.066 / 5.145 | -0.6% |
| common / scene | 4.849 / 4.898 | 4.815 / 4.865 | -0.7% |
| common / static_glb | 5.515 / 5.597 | 5.555 / 5.632 | +0.7% |
| common / rigged_glb | 5.056 / 5.134 | 5.056 / 5.149 | -0.0% |
| hands / scene | 4.858 / 4.913 | 4.815 / 4.875 | -0.9% |
| hands / static_glb | 5.541 / 5.622 | 5.576 / 5.660 | +0.6% |
| hands / rigged_glb | 5.052 / 5.128 | 5.093 / 5.154 | +0.8% |

[Raw measurements](evidence/iris-detail-benchmark/) include exact fixtures and CPU process metrics.

## Original eyelid margin

Three serial alternating release runs from bd2c625 versus original lid shading.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.718 / 3.769 | 3.818 / 3.884 | +2.7% |
| neutral / static_glb | 4.388 / 4.478 | 4.427 / 4.523 | +0.9% |
| neutral / rigged_glb | 5.011 / 5.106 | 5.093 / 5.182 | +1.6% |
| common / scene | 4.824 / 4.881 | 4.827 / 4.881 | +0.1% |
| common / static_glb | 5.558 / 5.619 | 5.554 / 5.650 | -0.1% |
| common / rigged_glb | 5.010 / 5.131 | 5.070 / 5.138 | +1.2% |
| hands / scene | 4.810 / 4.878 | 4.845 / 4.893 | +0.7% |
| hands / static_glb | 5.557 / 5.624 | 5.590 / 5.677 | +0.6% |
| hands / rigged_glb | 5.073 / 5.152 | 5.087 / 5.174 | +0.3% |

[Raw measurements](evidence/lid-detail-benchmark/) preserve exact fixtures and process data.

## Independent facial controls

Three serial alternating uninstrumented release runs from a64c149 against the four new facial shape controls. The common fixtures keep the additional morphs at zero to isolate compatibility and baseline cost. Each run has 120 samples per measured operation.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.683 / 3.776 | 3.742 / 3.824 | +1.6% |
| neutral / static_glb | 4.306 / 4.439 | 4.373 / 4.464 | +1.5% |
| neutral / rigged_glb | 5.036 / 5.144 | 5.042 / 5.150 | +0.1% |
| common / scene | 4.759 / 4.819 | 4.752 / 4.806 | -0.1% |
| common / static_glb | 5.482 / 5.583 | 5.466 / 5.565 | -0.3% |
| common / rigged_glb | 5.010 / 5.120 | 5.016 / 5.114 | +0.1% |
| hands / scene | 4.758 / 4.816 | 4.776 / 4.858 | +0.4% |
| hands / static_glb | 5.527 / 5.629 | 5.496 / 5.606 | -0.6% |
| hands / rigged_glb | 5.009 / 5.131 | 5.003 / 5.102 | -0.1% |

[Raw measurements](evidence/extended-face-benchmark/) preserve exact fixture fingerprints and process data.

## Proportion preset controls

Three serial alternating uninstrumented release runs using the same existing fixtures from 8f766fe versus the preset editor. No shared geometry algorithm was changed.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.796 / 3.867 | 3.806 / 3.863 | +0.3% |
| neutral / static_glb | 4.375 / 4.475 | 4.388 / 4.454 | +0.3% |
| neutral / rigged_glb | 5.098 / 5.190 | 5.115 / 5.191 | +0.3% |
| common / scene | 4.831 / 4.885 | 4.848 / 4.934 | +0.4% |
| common / static_glb | 5.529 / 5.600 | 5.592 / 5.662 | +1.1% |
| common / rigged_glb | 5.065 / 5.139 | 5.031 / 5.183 | -0.7% |
| hands / scene | 4.838 / 4.893 | 4.833 / 4.901 | -0.1% |
| hands / static_glb | 5.559 / 5.639 | 5.605 / 5.675 | +0.8% |
| hands / rigged_glb | 5.034 / 5.145 | 5.122 / 5.192 | +1.8% |

[Raw measurements](evidence/proportion-presets-benchmark/) include fixture and process metrics.

## Arm surface refinement

Three serial alternating uninstrumented release runs from 6240093 against the original arm relief changes.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.745 / 3.792 | 3.743 / 3.809 | -0.0% |
| neutral / static_glb | 4.341 / 4.448 | 4.363 / 4.482 | +0.5% |
| neutral / rigged_glb | 5.099 / 5.167 | 5.080 / 5.163 | -0.4% |
| common / scene | 4.773 / 4.851 | 4.822 / 4.869 | +1.0% |
| common / static_glb | 5.553 / 5.626 | 5.518 / 5.657 | -0.6% |
| common / rigged_glb | 5.056 / 5.160 | 5.076 / 5.178 | +0.4% |
| hands / scene | 4.788 / 4.863 | 4.835 / 4.890 | +1.0% |
| hands / static_glb | 5.470 / 5.584 | 5.567 / 5.656 | +1.8% |
| hands / rigged_glb | 5.053 / 5.144 | 5.025 / 5.107 | -0.6% |

[Raw measurements](evidence/arm-relief-benchmark/) preserve fixture and process data.

## Fitted tank armholes

Three alternating serial uninstrumented release runs from 39661cb against the final armhole cut, using identical benchmark harness source (new --tank flag) for both builds. The tank uses the neutral shape and outfit 2; the previous common/hand workloads remain unchanged.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| tank / scene | 3.792 / 3.872 | 3.807 / 3.881 | +0.4% |
| tank / static_glb | 4.376 / 4.463 | 4.460 / 4.543 | +1.9% |
| tank / rigged_glb | 5.005 / 5.077 | 5.057 / 5.195 | +1.0% |
| neutral / scene | 3.821 / 3.871 | 3.808 / 3.888 | -0.3% |
| neutral / static_glb | 4.431 / 4.516 | 4.450 / 4.546 | +0.4% |
| neutral / rigged_glb | 5.086 / 5.227 | 5.133 / 5.218 | +0.9% |
| common / scene | 4.837 / 4.891 | 4.840 / 4.914 | +0.1% |
| common / static_glb | 5.588 / 5.646 | 5.639 / 5.709 | +0.9% |
| common / rigged_glb | 5.106 / 5.211 | 5.179 / 5.244 | +1.4% |
| hands / scene | 4.839 / 4.901 | 4.876 / 4.931 | +0.8% |
| hands / static_glb | 5.597 / 5.676 | 5.643 / 5.725 | +0.8% |
| hands / rigged_glb | 5.037 / 5.186 | 5.124 / 5.243 | +1.7% |

[Raw measurements](evidence/tank-armhole-benchmark/) preserve exact fixture fingerprints, counts and process data.

## Shoulder socket relaxation

Three alternating serial uninstrumented release runs from a075a66 against the localized four-pass shoulder relaxation, including the separate tank fixture.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| tank / scene | 3.821 / 3.874 | 3.930 / 3.984 | +2.9% |
| tank / static_glb | 4.474 / 4.552 | 4.575 / 4.670 | +2.3% |
| tank / rigged_glb | 5.086 / 5.192 | 5.142 / 5.237 | +1.1% |
| neutral / scene | 3.812 / 3.881 | 3.948 / 4.027 | +3.6% |
| neutral / static_glb | 4.454 / 4.560 | 4.539 / 4.635 | +1.9% |
| neutral / rigged_glb | 5.155 / 5.245 | 5.251 / 5.368 | +1.9% |
| common / scene | 4.882 / 4.946 | 4.975 / 5.019 | +1.9% |
| common / static_glb | 5.648 / 5.728 | 5.746 / 5.814 | +1.7% |
| common / rigged_glb | 5.170 / 5.256 | 5.257 / 5.329 | +1.7% |
| hands / scene | 4.882 / 4.940 | 4.979 / 5.031 | +2.0% |
| hands / static_glb | 5.630 / 5.707 | 5.731 / 5.807 | +1.8% |
| hands / rigged_glb | 5.194 / 5.278 | 5.220 / 5.331 | +0.5% |

[Raw measurements](evidence/shoulder-junction-benchmark/) preserve fixture counts and process data.

## Reference comparison controls

Three serial alternating uninstrumented release runs from e8d2e11 with existing geometry fixtures. The reference is a single session-only Character; this measures unchanged scene and GLB work, not reference button event latency.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.860 / 3.919 | 3.932 / 4.001 | +1.9% |
| neutral / static_glb | 4.566 / 4.659 | 4.544 / 4.673 | -0.5% |
| neutral / rigged_glb | 5.202 / 5.282 | 5.190 / 5.278 | -0.2% |
| common / scene | 4.976 / 5.038 | 4.996 / 5.052 | +0.4% |
| common / static_glb | 5.729 / 5.819 | 5.693 / 5.790 | -0.6% |
| common / rigged_glb | 5.257 / 5.335 | 5.186 / 5.289 | -1.4% |
| hands / scene | 4.969 / 5.026 | 4.959 / 5.023 | -0.2% |
| hands / static_glb | 5.726 / 5.820 | 5.738 / 5.831 | +0.2% |
| hands / rigged_glb | 5.244 / 5.378 | 5.251 / 5.337 | +0.1% |

[Raw measurements](evidence/reference-preview-benchmark/) preserve fixture and process data.

## Pose mirror and reset controls

Three serial alternating uninstrumented release runs from d67922e using the existing neutral, common and hand fixtures; the original geometry algorithm is unchanged.

| Fixture / operation | Before p50 / p95 ms | After p50 / p95 ms | p50 change |
|---|---:|---:|---:|
| neutral / scene | 3.900 / 3.972 | 3.882 / 3.924 | -0.5% |
| neutral / static_glb | 4.532 / 4.601 | 4.537 / 4.634 | +0.1% |
| neutral / rigged_glb | 5.143 / 5.232 | 5.182 / 5.280 | +0.8% |
| common / scene | 4.991 / 5.046 | 4.988 / 5.045 | -0.0% |
| common / static_glb | 5.721 / 5.778 | 5.682 / 5.778 | -0.7% |
| common / rigged_glb | 5.225 / 5.286 | 5.207 / 5.276 | -0.4% |
| hands / scene | 4.989 / 5.048 | 4.966 / 5.018 | -0.5% |
| hands / static_glb | 5.738 / 5.816 | 5.699 / 5.764 | -0.7% |
| hands / rigged_glb | 5.231 / 5.318 | 5.209 / 5.283 | -0.4% |

[Raw measurements](evidence/pose-tools-benchmark/) preserve fixture and process data.

## Closed-mouth smile and frown controls

Three serial alternating uninstrumented release runs on the same Omarchy
host, 120 samples per operation per batch. The old neutral/common/hand
fixtures leave the expression at zero, preserving prior fixture bytes.
Median of batch medians for neutral scene construction: 3.886 → 3.938 ms
(+1.4%); common scene: 4.979 → 5.041 ms (+1.3%). These are about 0.06 ms
of extra CPU work, with no additional topology or dependency. This is
not a GPU or per-frame measurement. [Raw runs](evidence/smile-benchmark/).

## Philtral relief

Three serial alternating release runs on the same host, 120 samples/operation. Median of batch medians: neutral scene 3.911 → 3.973 ms (+1.6%); common scene 4.979 → 4.934 ms (-0.9%). No topology or dependency changes. [Raw results](evidence/philtrum-benchmark/).

## Head-and-shoulders camera target

`cargo run --manifest-path graphics/Cargo.toml --locked --release --example benchmark_face_target` measures the shared camera-target calculation only. Three serial runs on the same Omarchy host, five 100,000-call batches per fixture per run after warmup; median 80.9 ns/call neutral and 120.9 ns/call with height, leg, spine and head changes. The camera action does not regenerate geometry; export bytes and all tested prior packets are unchanged. [Raw data](evidence/face-framing-benchmark/).

## Cheekbone relief and facial fullness

Three serial alternating release runs on the same host, 120 samples/operation. Median of batch medians: neutral scene 3.975 → 4.008 ms (+0.8%); common scene 5.237 → 5.246 ms (+0.2%). No topology or dependency changes. [Raw results](evidence/cheek-benchmark/).

## Independent hair color

Three serial alternating release runs on the same Omarchy host, 120 samples per operation. The existing common and neutral fixture colors remain default. Median of batch medians: neutral scene 3.977 → 3.991 ms (+0.3%); common scene 5.200 → 5.271 ms (+1.4%). No new topology/dependency; no GPU claim. [Raw results](evidence/hair-color-benchmark/).

## Tapered scalp edge

Three serial alternating release runs on the same host, 120 samples/operation. Median of batch medians: neutral scene 3.941 → 4.004 ms (+1.6%); common scene 5.199 → 5.202 ms (+0.1%). No new dependency or draw. [Raw results](evidence/hairline-taper-benchmark/).
