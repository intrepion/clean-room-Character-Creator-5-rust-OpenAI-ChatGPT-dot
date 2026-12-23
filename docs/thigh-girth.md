# Independent thigh girth

A signed body shape control changes the proximal thigh independently of
global body mass, hip width and leg length. The smooth atlas envelope
ends at the unchanged hip junction and knee rings. Sagittal depth changes
by up to 26% near the middle of the thigh; lateral expansion is stronger
on the outer side, retaining clearance on the inner side. Fitted bottoms
follow the existing skin anchors, including combined morphs and poses.
No topology, joint, UV, material or dependency additions are needed.

The new V20 field is present only when nonzero. All earlier snapshots
remain byte-exact. The desktop panel, browser and mobile client sources
expose the control; the headless CLI supports V20 replays.
Core and geometry regressions failed before implementation. Full
core/geometry unit suites and strict Clippy passed; the direct geometry
checks verify the proximal ring depth, unchanged unrelated vertices and
topology, and fitted bottoms under combined hip-width, body mass and
leg-length/pose changes. Core measured 415/415 engine lines and 184/184
branch outcomes, headless 149/149 and 62/62, storage 76/76 and 12/12.

Swift/Kotlin native host session and actual software GLES rendering
passed. All prior 42 project files, 80 GLBs, 37 preview packets, and 24
camera packets matched the previous host evidence exactly. The new
project, GLBs and preview packet match between Swift and Kotlin. The
independent validator reports zero errors and warnings for the static
and rigged files; reconstructed skin positions agree within 0.087 µm.
The preview packet matches the GLB (24,959 vertices, 138,870 indices).
This is not a physical mobile SDK/device check.

Both direct browser hosting paths passed 43 tests each, including
actual rendered lower-body change and exact reset; all 122 prior project
and GLB artifacts remain byte-exact. The new V20 browser project matches
the native host project exactly; static positions agree within 0.12 µm,
independent skin reconstruction within 0.087 µm, and the browser static
and rigged files independently validate. Geometry body coverage is
621/621 measured lines and 74/74 reported branches; all geometry floors
pass without reductions.

![Actual browser lower-body edit](evidence/thigh-girth-browser.png)

The desktop panel's former 290-unit row budget could not fit the new
25th row at the existing 12-unit minimum. A test-first layout failure
led to a 300-unit row budget, a slightly shorter appearance tile and
vertically centered step glyphs. The last row, appearance and undo
hit boxes remain disjoint. All desktop tests and strict Clippy passed;
panel 568/568 lines and 102/102 branch outcomes, session 239/239 and
20/20. The eight browser-model tests (96/96 lines, 8/8 branches) and
twelve mobile ABI tests (141/141 and 32/32, preview 57/57 and 30/30)
also pass. Root/subpath new project and GLB files are exact and both
new GLB pairs independently validate without errors or warnings.

The compound V20 fixture (maximum thigh and body mass, minimum hip
width, changed leg length, independent hip spread/flex, knee and ankle
pose) also validates with zero errors/warnings and reconstructs within
0.093 µm. Sixteen extreme combinations of hip width, mass, leg length
and thigh girth retain at least 4 mm medial clearance per side in the
three edited bind-space rings. Actual desktop packing is byte-exact
against the corresponding mobile preview.

The combined transactional browser suite passed 48 tests on each
hosting path (96 combined, 86 direct plus two targeted runs).
All 128 direct project and GLB artifacts match the combined runs exactly.

Serial uninstrumented release workload on Omarchy (three alternating
120-sample batches per operation, median of batch medians): neutral scene
3.990→3.991 ms (+0.02%), common 5.320→5.320 ms (+0.01%), hands
5.333→5.325 ms (-0.15%). Default export medians vary -0.36% to +0.88%.
Default fixture fingerprints, topology and file sizes remain exact.
Three active-girth batches compare the common fixture with neutral
girth: scene 5.317→5.322 ms, static export 5.907→5.888 ms, rigged
5.435→5.428 ms; same topology and GLB sizes, benchmark executable size
unchanged at 869,696 bytes. These are CPU timings, not GPU/displayed
FPS. [Raw CSV and fixture records](evidence/thigh-girth-benchmark/)
are retained.

![Actual isolated native panel, all 25 morph rows and thigh edit](evidence/thigh-girth-native.png)

The full panel-driven native workflow passed, including the new control,
edit and exact viewport reset. All 19 prior project snapshots and six GLB
files are byte-identical; the new V20 snapshot has exactly 123 bytes.
Keyboard verification is recorded separately.

The independent keyboard-driven workflow also passed. All 17 of its
prior project snapshots and six GLB files remain byte-identical, with
a new 123-byte V20 fixture. Full renderer and desktop tests and strict
desktop Clippy pass. Both workflows preserve 36 prior project snapshots
and 12 GLBs in total.
