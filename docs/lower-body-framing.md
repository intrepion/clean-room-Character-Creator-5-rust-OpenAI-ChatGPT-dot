# Lower-body inspection

The new lower-body view centers the hips and both posed feet, using the
existing authored rig and one lightweight pose evaluation. It follows
height and leg-length morphs, asymmetrical hip flex/spread and knee
motion, and the displayed reference character. The 1.9 m starting
distance gives a closer view of leg proportions and fitted trousers.
Changing views does not change the model, undo history, saved project
or GLB. Orbit, zoom and returning to full body remain available.

The desktop LEG button (D shortcut), browser Lower body button and
native mobile client sources use the same shared target. The native
panel retains all six prior framing buttons and their hit centers.

![Actual browser lower-body focus](evidence/lower-body-view.png)

Test-first geometry regression checks the midpoint of both hip anchors
and both independently posed feet, reflection and morph-dependent
target movement. All geometry tests, desktop tests and strict Clippy
pass. Coverage: pose 379/379 lines, 56/56 branch outcomes; desktop
session 240/240 and 20/20; panel 571/571 and 104/104; renderer library
128/128 and 38/38, GPU adapter 184/184 and 12/12; mobile ABI 147/147
and 32/32, preview 57/57 and 30/30; browser model 96/96 and 8/8.
Existing floors are unchanged or increased.

Both direct browser paths passed 44 checks each, including actual
redraw, pose movement/undo, exact full-body return and unchanged
project/GLB. All 128 prior browser artifacts are byte-exact.
The separate targeted browser check also passed.

Swift and Kotlin host sessions produced exact 48-byte neutral and
posed camera packets, matching desktop Rust camera calculation
byte-for-byte. Prior 44 project files, 84 GLBs, 39 preview packets,
and 24 camera packets are unchanged. The new posed project, static
and rigged GLBs, packet and camera match between the two native hosts.
Both GLBs independently validate without errors/warnings; independent
rig reconstruction agrees within 0.140 µm. The preview packet matches
the static GLB (24,959 vertices, 138,870 indices). Actual software GLES
draws both focus views, repeats pixels exactly, and restores the
full-body frame with the same vertex buffers. No physical device or
hardware GPU validation is claimed.

The desktop's actual scene packer produces byte-identical mobile
preview geometry for the posed fixture.

The combined transactional-save browser suite passed 49 checks at each
hosting path (98 combined, 88 direct, one additional targeted check).
All 128 direct project and GLB artifacts match the combined runs exactly.
Forty mobile preview-to-GLB checks passed. Existing replay and dependency
checks passed, with zero external core production dependencies.

The lightweight camera target was measured in a serial uninstrumented
release workload on Omarchy. Five alternating batches of 100,000
iterations, with warmup and identical bitwise targets, compare two
independent foot-rig queries to the shared one-rig implementation.
Median per target: neutral 215.0→110.9 ns (-48.4%), posed 281.1→155.7 ns
(-44.6%). This measures only the CPU camera target, not frame time.
[Raw timing data](evidence/lower-body-camera-benchmark.csv).

![Native panel preview of both legs at 45° hip spread](evidence/lower-body-native.png)

The complete isolated panel-driven workflow passed. Lower-body focus
moves the view, responds to hip articulation, and returns to exactly
the same viewport pixels after pose reset. All 20 prior project snapshots
and six GLB files are byte-identical. The view is inspection-only.

The complete keyboard-driven native workflow also passed, including
the D shortcut and exact lower-body pose reset. All 18 prior project
snapshots and six GLBs match byte-for-byte (38 projects and 12 GLBs
across both native workflows). Renderer/desktop tests and strict
desktop Clippy pass.
