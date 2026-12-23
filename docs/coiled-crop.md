# Original coiled crop hairstyle

The fifth hairstyle is a compact dark-brown coiled crop. Rounded sculpted
lobes use a continuous original 3D field sampled at canonical bind
coordinates, rather than an angular texture or moving world-space
pattern. The existing clipped scalp attachment, positive clearance,
deformed geometry and grayscale pigment path are retained. The field
fades to a stable color at the polar cap. This is a stylized sculpted
hair shell, not individual simulated curls or photographic hair.

The first four style values and their existing defaults, hair-color
overrides, project formats and vertex topology are unchanged. The new
value 4 has a distinct V21 canonical magic with the same 123-byte
maximum project size; old values retain their previous byte encodings.
A legacy project with a new style value or a V21 project with an old
style value is invalid even after checksum repair. V21 replay is required
for the new style. See [format](format.md#v21-coiled-crop-hairstyle).

The core tests failed before implementation and now verify the new
discriminant, exact undo/redo and reset to the previous format, and
rejection in earlier replay versions. Hair geometry tests initially
failed because the fifth style did not exist and now verify all five
valid, distinct meshes, bounded clearance and original pigment retained
under geometry edits and recolor. Actual client verification is underway.

![Actual browser face viewport before and with the fifth original crop](evidence/coiled-crop.png)

All geometry targets and core tests pass with 491/491 engine lines,
194/194 branch outcomes, 153/153 headless lines and 64/64 branches.
Hair has 188/188 lines and 20/20 branches; the new measured floors are
enforced. All ten release exports (five static/rigged pairs) validate
independently with zero errors/warnings and all five reconstructed poses
match. The fifth neutral model contains 24,007 vertices and 133,170
indices; it is 1,405,060 bytes static and 1,992,364 bytes rigged.
The appearance is deliberately stylized: rounded raised locks and a
different crown outline, not detailed individual coiled hair strands.

All 168 actual browser tests passed across three paths. The new style
survives save/reload, exact undo/redo, static/rigged export and reset,
and all 165 previous GLBs and 66 project files are byte-identical.
Actual Swift/Kotlin host integration passed with exact new project,
GLB and preview bytes between languages; all 110 prior GLBs, 59 ordinary
project files, 32 camera packets and 41 preview packets remain exact.
Both new host previews match the production optimized desktop packer
byte-for-byte, and software GLES tests pass. Physical mobile execution
and Blender import remain separate acceptance work.

Across the three browser base paths, all three new project/static/rigged
file triplets are byte-identical; the three new project files also match
the Swift, Kotlin and desktop panel export exactly. Independent
cross-client static comparison of the 24,007 vertices matches topology,
colors and UVs, with maximum position difference 0.060 micrometres and
normal difference 0.00000260. All 171 browser GLBs and 114 mobile GLBs
independently validate. The isolated desktop panel passed its new
separate V21 project save and byte-exact reopen/export plus every
previous fixture.

Both independent native desktop walkthroughs pass. All 20 previous GLBs
and 48 previous saved files are exact, with three additional validated
coiled GLBs per walkthrough, including the reopened byte-identical
static export and independently reconstructed rig. Browser, mobile and
both desktop clients produce the same V21 canonical project.

## CPU preparation and export cost

Three alternating release runs on Omarchy ARM64, 120 samples per
operation after warmup; no concurrent application build or native test.
Median of run medians:

| Operation | Short crop | Coiled crop |
| --- | ---: | ---: |
| Scene | 3.889 ms | 4.016 ms |
| Static GLB | 4.642 ms | 4.657 ms |
| Rigged GLB | 5.216 ms | 5.327 ms |

The new preset has 40 extra vertices, 78 extra triangles, 2,372 extra
static GLB bytes and 3,332 extra rigged GLB bytes. Scene preparation is
about 3.3% slower in this particular comparison. This compares two
different hairstyles, not a regression in any old preset or measured
GPU frame rate. [Raw samples](evidence/coiled-crop-benchmark/) include p95.
