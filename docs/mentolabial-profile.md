# Original lower-lip to chin transition

The original central transition between the lower lip and chin had
a shallow fold of 2.131–2.969 mm across the independent ChinDepth
extremes. Refine the central depression with a bounded taper toward
the lateral jaw, retaining the lower lip, chin control, expression
and mouth anatomy. No new morph or project format.

![Previous and revised face, front and side views](evidence/mentolabial-profile.png)

Test-first the prior shallow depth failed the desired 3.5–6 mm
profile. The revised low/default/high chin-depth folds are
4.964/4.545/4.126 mm; lateral chord depth remains within 0.052 mm
of zero. All geometry targets and strict Clippy pass; library
source has 267/267 measured lines and 30/30 reported branches,
other floors unchanged.

Independent static and skinned GLB validation produced zero errors
and warnings, reconstructed positions agree within 0.087 µm.
Neutral 177 skin vertices change up to 2.300 mm; lip and lip-rim
geometry follows. When the mouth is open, the attached interior,
lower teeth and tongue follow updated rim placement. All other
parts, indices, vertex counts, weights, rig nodes and inverse binds
remain exact. No additional mesh, draw call, dependency or texture.

The direct browser suite passed 38 tests each at root and subpath.
78 GLBs passed the semantic comparator for the scoped skin and oral
changes; 32 project files remained byte-exact. Swift/Kotlin host
smokes passed, 72 GLBs expected changes and 39 project/16 camera
fixtures exact. All 32 preview packet/GLB comparisons passed; the
neutral desktop packer exactly matches the mobile packet (24,959
vertices, 138,870 indices). GLES software rendering passed. V17
browser/mobile projects match byte-for-byte; positions agree within
0.060 µm and rigged reconstruction within 0.087 µm. Four cross-platform
GLBs validated 0 errors/0 warnings. Physical device or Blender
acceptance is not claimed.

Three alternating uninstrumented release batches of 120 samples:
neutral scene 3.985→3.988 ms, static GLB 4.745→4.710 ms, rigged
GLB 5.384→5.397 ms. All nine medians within 0.75%; benchmark
executable size unchanged. CPU preparation/export timing only,
not displayed FPS.

The combined transactional-storage browser suite passed 43 tests
at the root and 43 at project subpath; all 110 direct project
and GLB artifacts remained byte-identical.

Both isolated native keyboard and panel runs passed, as did the
renderer software-GLES regressions, desktop tests and strict Clippy.
All 32 prior project snapshots are byte-identical, and the 12 native
GLBs differ only in the expected local skin and oral geometry.
Maximum measured movement was 2.300002 mm.
