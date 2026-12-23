# Original conchal pigmentation

A small mirrored region of richer cartilage coloration distinguishes
the inner bowl of each existing ear from the surrounding skin.
This is subtle material pigment, not baked lighting, a separate
pinna, or an open ear canal. The original bind-space cylindrical
head atlas controls the footprint; the shared morph height range
excludes body and garment vertices. The compact falloff gives
continuous color across the bowl and rim. No new dependencies,
draw calls, geometry, UVs, buffers or saved fields.

![Before and after original conchal pigmentation](evidence/ear-pigment.png)

The test-first regression originally found no localized red-channel
variation. It now verifies bilateral pigment, unchanged unrelated
red channels, bounded localized changes, and identical UV-bound red
values through height, head width, ear projection, leg length, pose
and skin palette changes. The existing skin bounds remain valid.
Geometry scene coverage is 1041/1041 lines and 96/96 branch outcomes.

Independent GLB comparison shows exactly 34 neutral ear skin
vertices change color, with every other byte and the full JSON
identical in both static and rigged GLB. Both files validate with
zero errors/warnings. The same comparison passes 50 prior mobile
host GLBs; 44 prior project and camera artifacts remain byte-exact.

All 62 browser checks (31 per hosting path) and Swift/Kotlin
host sessions passed. For both browser paths, all 54 prior GLBs
change only the original ear tint and 18 project exports stay
byte-identical. The V12 browser root/subpath exports agree exactly;
native/Wasm positions agree to 0.12 µm and static/rigged skin
reconstruction to 0.087 µm; 27 browser GLBs validate cleanly.
Twenty-three previous mobile preview packets retain exact position,
normal and index bytes, with localized RGB changes only. Of 45
previous GLES frames, 18 change, at most 10 pixels each. The
independent closeup at 90° changes 3,739 pixels with a maximum
5/2/1 RGB channel difference. This is intentionally restrained;
it does not substitute for true sculpted ear anatomy.

Both complete real native desktop panel and keyboard workflows,
offscreen GPU renderer tests, and Clippy passed. All eight prior
native GLBs have only localized ear color differences, and all
14 native projects retain exact bytes.

Three alternating uninstrumented Linux ARM64 release batches
measured neutral scene 4.127 → 4.138 ms (+0.26%), common scene
5.445 → 5.487 ms (+0.78%), hands scene 5.403 → 5.509 ms
(+1.95%). The deterministic fixture fingerprints, counts and GLB
sizes are unchanged. These are CPU scene timings, not displayed FPS.
