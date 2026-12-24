# Separate opposing dental crowns at narrow openings

The earlier mouth pilot placed both rows at fixed offsets from the
aperture edges, so opposing crowns interpenetrated as the jaw opened
slightly. The new regression initially found a 10.49 mm vertical
overlap at height -1000, smile -1000, jaw opening 1.

Preserve each authored crown's size and topology, but recess the two
rows symmetrically along the vertical axis when the opening does not
accommodate both crown heights. Root placement remains sampled from
the original head surface. This creates at least 0.1 mm nominal
height-scaled vertical clearance between opposing crowns; wider
openings need less or no adjustment. Closed-mouth scenes retain the
former byte representation and no project format changes.

The new test checks all six opposing pairs for 45 combinations of
height, smile and positive opening. All 40 eye/oral integration tests
and the complete 151-test geometry suite passed. Existing closure,
recess, mouth-rim and pose-attachment checks remain intact. On one
saved open-mouth character, exactly the upper and lower tooth
position buffers changed; all other primitive buffers and materials
were byte-identical. One prior closed-mouth native export matched
byte-for-byte. Independent static and rigged GLB validation reported
zero errors/warnings and reconstruction matched at 0.20 micrometres.

The local software diagnostic compares the same character at three
view angles. It shows the two rows separating rather than occupying
the same vertical space. This is a stylized dental clearance fix,
not a biomechanical jaw model, full gingiva/roots, or a claim that
every possible morphology is collision-free. Full browser/mobile/native
integration and measured performance remain pending.

Clippy and the full measured geometry coverage suite passed; the scene
floor increased to 1694/1694 lines and 156/156 branch outcomes. All
other authored geometry files retain their existing 100% floors. No
gate or dependency changed.

A local uninstrumented release comparison then ran three alternating
before/after batches of the existing deterministic `--jaw` benchmark
on Omarchy ARM64, 120 samples per operation and ten warmups. Both builds
used the same locked Cargo inputs and `CARGO_INCREMENTAL=0`. Median of
the three batch medians (milliseconds):

| Workload | Scene before → after | Static GLB before → after | Rigged GLB before → after |
| --- | ---: | ---: | ---: |
| Neutral | 3.829 → 3.865 | 4.517 → 4.528 | 5.196 → 5.241 |
| Half-open | 4.337 → 4.334 | 5.111 → 5.111 | 5.788 → 5.758 |
| Open | 4.507 → 4.500 | 5.267 → 5.215 | 5.960 → 5.931 |

All benchmark project fingerprints, vertex/triangle counts and export
byte lengths matched. Differences in median time were under 1% for
these three workloads; this is a local CPU timing observation, not a
physical-display/GPU benchmark or a claim of statistically significant
speedup. Full cross-client rendering/replay verification remains
pending.
