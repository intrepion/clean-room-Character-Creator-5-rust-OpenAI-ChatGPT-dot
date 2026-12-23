# Independent hip spread articulation

The original hip pivots now support signed outward/inward stance angles
independently of hip flex and knee/ankle rotations. Positive means opening
the leg away from the midline; the other side uses the mirrored rotation
axis. The existing hip weights blend the proximal thigh/pelvis transition.
The bounded -15 to +45 degree pose controls are intended for sculpting
poses, not collision detection, ground locking or medical simulation.
The existing 37-joint hierarchy and mesh topology/UVs remain unchanged;
zero spread uses the exact previous hip quaternion. Mirror/reset and
undo/redo are shared engine operations.

![Actual browser full-body pose at +45° hip spread on both legs](evidence/hip-spread-browser.png)

Web and native mobile UI source exposes both fields. Desktop pose page
six is HIP SPREAD (keys 5/6), with a shared safe page range for panel
and keyboard. V19 is canonical only on nonzero spread; clearing it
preserves V1–V18 bytes including forearm twist. Old replay headers reject
the new fields, and current replay/CLI support them. Legacy replay checks
remain exact. Core test-first rejected the missing fields and geometry
test first observed no displacement. The final distal leg test agrees
with independent rotations around the bind pivot within 0.01 mm, with
more than 300 vertices moving outward by at least 0.20 m on each side;
the opposite distal lane and upper body remain unchanged. Proximal pelvis
blend may move naturally with the thigh.

All workspace, geometry and desktop unit tests and strict Clippy pass;
measured production coverage is engine 406/406 lines,172/172 branches;
CLI 145/145,60/60; storage 76/76,12/12; pose 370/370,56/56; desktop
session 239/239,20/20; panel 567/567,102/102. Coverage floors only rise.
Both actual browser paths pass 42 tests each; every one of the 116 prior
project/GLB artifacts matches byte-for-byte. Swift/Kotlin host checks pass
with all prior 76 GLBs,40 snapshots,35 packets and24 cameras exact; the
new V19 exports match across hosts and the 36 preview/GLB packet checks
pass. Software GLES actual rendering passes. Desktop packer matches
mobile packet exactly (24,959 vertices and 138,870 indices). The browser
and native project files are identical; static positions agree within
0.12 µm and independent rig reconstruction within 0.135 µm. Six new
GLBs validate with no errors/warnings. An additional asymmetric hip spread,
flex, knee/ankle and hip-width/leg-length fixture validates twice and
reconstructs within 0.162 µm. Physical mobile SDK/device and isolated
native interaction verification remain pending.

The combined transactional browser suite passed 47 checks at each
hosting path (94 combined; 178 total). All 122 direct project and GLB
artifacts match the combined runs byte-for-byte. The browser bridge model
suite passed eight tests, with 96/96 production lines and 8/8 reported
branch outcomes. The mobile ABI suite passed twelve tests; lib.rs
141/141 lines, 32/32 branches, preview.rs 57/57 lines, 30/30 branches.

Serial uninstrumented release benchmark on Omarchy, three alternating
before/after batches of 120 samples per operation, median of batch
medians: neutral 4.029→4.014 ms (-0.35%), common 5.323→5.318 ms
(-0.10%), hands 5.328→5.335 ms (+0.13%). Default static/rigged export
medians varied from -0.15% to +0.33%, with all fingerprints, geometry
counts and GLB sizes identical. Three active-angle batches compare the
same common fixture with hip spread: 5.322→5.372 ms scene (+0.93%),
5.912→5.957 ms static, 5.511→5.451 ms rigged. The static file is eight
bytes smaller and rigged file 28 bytes larger (pose metadata).
The benchmark executable grew 1,512 bytes (868,184→869,696).
These are CPU workload timings rather than displayed FPS.
[Raw benchmark data](evidence/hip-spread-benchmark/) are retained.

Both full isolated native interaction workflows passed, including the
new hip-spread controls, exact neutral pose reset and save/reopen.
All 34 prior native project snapshots and 12 GLBs remain byte-identical.
Each workflow captured a new 121-byte V19 snapshot. Full renderer and
desktop tests and strict desktop Clippy passed.
