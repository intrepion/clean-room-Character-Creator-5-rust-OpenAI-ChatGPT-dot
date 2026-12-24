# Independent head pitch

The appended head pitch field, expressed in tenths of a degree, allows
a 30° tilt in either direction. It composes with the existing head yaw
without changing the neck pivot or adding a new rig joint. A zero tilt
uses the exact older yaw-only rotation. The face, eyes, brows, mouth
and scalp follow the head rig. Pose mirroring leaves tilt unchanged.

![Original rendered front and profile diagnostics](evidence/head-pitch.png)

The browser and native editors expose tilt in the head/torso selections
or existing hip/head page. Undo, redo, reset and saved projects use the
existing deterministic command model. A nonzero tilt is stored using
[V23](format.md#v23-independent-head-pitch); neutral tilt preserves the
canonical older project bytes. The original mesh remains a sculptural
pilot rather than a photorealistic head or a soft-tissue simulation.

Four static/rigged diagnostic pairs (neutral, either tilt extreme and
combined yaw/tilt) independently validate without errors or warnings.
Reconstructed skin geometry matches the static export to within
1.82e-7 in position and 1.40e-7 in normal components. The engine and
geometry production-source coverage checks pass at 100% of measured
lines and branches.

The actual browser suite passed all 186 checks (62 in each of the root,
custom-subpath and Pages-path deployments). The new fixture exercises
the viewport, undo/redo, save and reload; all 201 older GLBs and 84 older
project snapshots remain byte-identical. All 207 exported browser GLBs
validated independently. Swift and Kotlin host smoke, software GLES,
and Swift app source parsing passed. All 138 mobile exports validated;
the previous 134 GLBs, 71 projects, 32 cameras and 53 preview packets
remain byte-identical. The new mobile preview matches the actual desktop
packer exactly, including all 24,121 vertices and 133,596 indices.
The head-pitch project bytes agree across CLI, desktop panel, browser,
Swift and Kotlin; static mesh comparisons across native and WebAssembly
match within 5.97e-8 position and 2.60e-6 normal components. Hardware
mobile and physical GPU acceptance remain separate.

Both actual isolated native desktop walkthroughs passed (panel and
keyboard). All 44 GLBs validate without errors or warnings; all 40
older GLBs and 59 older saved projects remain byte-identical. The
new V23 snapshot and static/rigged GLBs match the CLI reference exactly,
and resetting pitch restores the original rendered viewport. The
desktop session and panel measured source coverage is 100% (262/262
and 653/653 lines, 20/20 and 112/112 branch outcomes).
