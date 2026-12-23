# Independent forearm twist

Two signed articulation controls rotate each wrist and connected hand
about its actual morphed elbow-to-wrist axis, tapering through the
existing wrist skin weights. Opposite sides use reflected axial vectors;
positive values mean corresponding anatomical motion rather than a global
rotation. Wrist flex and finger curl remain independent. Existing
thirty-seven joint hierarchy, inverse binds, skin weights and original
mesh topology stay unchanged. Range is ±70 degrees, a bounded artistic
pose control, not clinical anatomy or a dynamic skeletal simulation.

The browser and native mobile UI sources expose both controls. The native
panel's fifth pose page now groups gaze and twist together (keys 7/8 for
left/right twist). Shared mirror pose swaps these anatomical fields, reset
clears them, and undo/redo retains edits. V18 is a 117-byte canonical
snapshot only when either twist is nonzero, with exact V1–V17 rollback.
The headless CLI and replay support V18 and reject the new commands on
older replay headers. See [format](format.md#v18-forearm-twist).

Core and geometry test-first regressions failed before the controls and
rotation were implemented. Both sides' distal hand points agree with
independent Rodrigues rotations within 0.01 mm; more than 100 vertices
move meaningfully, unrelated lanes and topology remain exact. All core,
geometry, desktop unit tests and strict Clippy passed. Production core
coverage: engine 396/396 lines,166/166 branches; CLI 141/141,58/58;
storage 76/76,12/12. Pose source 356/356,54/54; native panel 555/555,
98/98; native session 239/239,20/20. Floors increased and legacy replay
checkpoints remain exact.

Both browser routes passed 41 tests each, including real hand redraw,
mirror/reset, V18 save/reopen and paired GLB exports. All 110 previous
browser artifacts remain byte-exact. Swift and Kotlin host suites passed
with identical V18 project/GLBs/preview; previous 38 projects,72 GLBs,
33 preview packets and 24 camera files are byte-exact. All 34 current
preview packets match their GLBs, and actual software GLES verification
passes including twist. Cross-native/WASM V18 projects match byte-exactly;
static positions agree within 0.12 µm and independent skinned reconstruction
within 0.123 µm. Six new browser/mobile GLBs independently validate without
errors or warnings. Physical mobile SDK/device validation and full actual
native interaction verification remain pending.

![Actual WebGL2 focused hand after forearm twist](evidence/forearm-twist-browser.png)

The combined transactional browser suite passed 46 tests on each hosting
path (92 combined), and all 116 direct project and GLB artifacts match
those runs byte-for-byte. Total browser checks: 174. A further non-neutral
fixture combines arm raise, elbow bend, wrist flex, finger curl, both
forearm twists, and arm length/shoulder morphs. Its static and rigged GLBs
independently validate with zero errors/warnings and reconstruct within
0.237 µm, confirming the wrist rotation composes with parent articulation.

The separate browser bridge model suite passed eight tests (96/96
production lines, 8/8 reported branch outcomes). The mobile ABI suite
passed twelve tests (lib.rs 141/141 lines, 32/32 branches; preview.rs
57/57 lines, 30/30 branches).

Serial uninstrumented release benchmarking on Omarchy used three
alternating before/after batches of 120 samples per operation.
Median-of-batch-medians scene time: neutral 3.981→4.007 ms (+0.65%),
common 5.303→5.308 ms (+0.09%), hands 5.323→5.334 ms (+0.21%).
Default static and rigged export medians varied by +0.06–0.38%;
all fixture fingerprints, topology counts and GLB sizes stayed exact.
Three extra batches compare the common fixture with active twist:
5.318→5.319 ms scene, 5.904→5.910 ms static, 5.489→5.413 ms rigged.
The active rigged file adds 32 bytes of quaternion metadata; static size
is unchanged. Benchmark executable increases 304 bytes (867,880→868,184).
These are CPU scene/export workloads, not displayed FPS or GPU timings.
[Raw results](evidence/forearm-twist-benchmark/) are retained.

Both full isolated native editor workflows passed (panel and keyboard),
including the new twist controls and exact neutral reset. All 32 prior
native project snapshots and 12 GLBs remain byte-identical. The new
117-byte V18 snapshots were captured in each workflow. Full renderer
and desktop tests and strict desktop Clippy passed.
