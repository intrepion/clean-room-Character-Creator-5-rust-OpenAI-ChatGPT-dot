# Original palm contours

The two intermediate connected palm rings now have shallow thenar and
hypothenar relief on the palmar side. The existing thumb socket,
wrist, dorsal surface and distal finger roots remain fixed. The pads
follow body mass and the original mirrored hand atlas. This adds no
vertices, triangles, runtime dependencies, saved fields or controls.

![Original exported hand before and after the palm relief, front and three-quarter views](evidence/palm-contours.png)

The software-rendered GLB comparison shows subtle fullness rather than
an exaggerated groove. This is not an anatomically realistic hand
acceptance claim or a physical-device/Blender import result.

## Verification

A test-first regression failed on the previous smooth ellipse, then
passed with the new pads on both hands and with dorsal and thumb-socket
samples unchanged. The 148 geometry tests and strict Clippy passed;
body source coverage 662/662 lines and 82/82 reported branch outcomes,
with all geometry source floors at 100%.

Across Balanced, Longline, Broad and Compact, all 12 cage/static/rigged
GLBs retain their original topology, UVs, materials, rig weights and
joint hierarchy. Each changes exactly 64 local palmar positions,
with maximum displacement 2.478 mm. Independent skin reconstruction
matches to within 0.087 micrometres. All 12 exports have zero validator
errors or warnings. The comparator additionally limits normal changes to
triangles neighboring the displaced vertices and their welded duplicates.
For long sleeves, the existing cuff interpolation adds a bounded second-hop
normal update; its fabric offset follows the same 8 mm clearance. The
Height cage retains exact target position deltas and only the local
normal deltas change, as expected under Y scaling.

Browser tests passed in all three hosting paths (60 per path), with
all 201 GLBs and their expression/rest-cage targets checked against the
previous exports and 84 project files unchanged. Swift and Kotlin host
and software GLES checks pass, with all 134 mobile GLBs locally bounded,
103 project/camera files byte-exact and 53 preview packets independently
matched to their GLBs. Existing topology, UVs, rig attributes and all
non-skin primitives are unchanged in these comparisons.

Both actual native panel and keyboard walkthroughs passed (20 GLBs and
29/28 project files respectively, all previous project bytes unchanged).
Long-sleeve fixtures propagate only the interpolated cuff normals; cloth
positions differ by less than 0.2 mm in the unchanged clearance rule,
and one derived rig-weight vector changes by about 1.3e-6 without any
joint-index changes. The two native body-only projects and GLBs remain
byte-identical across input modes, including independent reconstruction
of 24,854 vertices. All 40 native GLBs validated with zero errors or
warnings.

## Release CPU benchmark

On Omarchy ARM64, the existing uninstrumented `benchmark_scene
--short-crop` test ran three alternating before/after pairs, 120 samples
per operation per run. Same compiler, fixture fingerprint, vertices
(24,121), triangles (44,532) and static/rigged file sizes (1,411,104 / 2,001,440 bytes).
The medians of the three run medians were:

| Operation | Before | After | Change |
| --- | ---: | ---: | ---: |
| Scene rebuild | 3.802 ms | 3.879 ms | +2.02% |
| Static GLB | 4.496 ms | 4.511 ms | +0.33% |
| Rigged GLB | 5.153 ms | 5.175 ms | +0.44% |

The measured scene cost is about 77 microseconds in this fixture; the
small export changes are close to run-to-run variation. Median run p95
increased 3.94%, 0.13% and 0.69% respectively. These are CPU measurements,
not physical GPU timings or guarantees. [Raw benchmark evidence](evidence/palm-benchmark/).
