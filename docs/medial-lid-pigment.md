# Original inner eyelid pigmentation

The existing lid mesh now has a small warm pigment transition near the medial (nose-side) canthus. The two lid annuli mirror the color treatment in bind space, and the smooth localized UV weight fades to zero at the sampled outer attachment. Red and alpha are unchanged, and the original upper/lower margin and crease shading remains. This is a localized original pigment study suggesting the vascular region of the inner corner, not a separately modeled tear duct or realistic wet-eye material.

![Independent software closeups before and after](evidence/medial-lid-pigment.png)

The visual effect is intentionally subtle. In the same 368-pixel neutral eye crop, 1,286 pixels change at front view (maximum channel change seven), 664 at 25 degrees (maximum five) and six at 50 degrees (maximum one). Silhouette, geometry, materials, joint hierarchy, index topology, file encoding, vertex stride and draw count are unchanged; no new dependency or download.

The new test initially failed before implementation and then passed for both eyes in neutral, alert and closed lids. It requires a warmer medial edge, fade into skin, mirrored location, stable periodic seam and bounded opaque colors. All 38 eye tests and full geometry targets passed, strict Clippy passed, and measured geometry coverage remains 3,404/3,404 lines and 362/362 branch outcomes. Six exact before/after GLB pairs (static and rigged neutral, blink and gaze) independently validate without errors or warnings. A byte-level comparator confirms only medial eyelid color bytes changed (60–62 vertices per character), retaining red/alpha, exact geometry, rig transforms and buffer sizes. Reconstructed rigged positions match static within 0.103 micrometres. These are local software and export checks, not physical-device or Blender import acceptance.

## Release CPU measurements

Three alternating baseline/variant runs, 120 samples per operation after warmup, on Omarchy ARM64 with no concurrent build. Median of run medians:

| Fixture | Operation | Baseline | Variant |
| --- | --- | ---: | ---: |
| Neutral | Scene | 3.945 ms | 3.883 ms |
| Neutral | Static GLB | 4.624 ms | 4.595 ms |
| Neutral | Rigged GLB | 5.312 ms | 5.339 ms |
| Common edited | Scene | 5.257 ms | 5.259 ms |
| Common edited | Static GLB | 6.011 ms | 5.958 ms |
| Common edited | Rigged GLB | 5.407 ms | 5.387 ms |

All medians are within 1.6%; no speedup claim. The benchmark executable is 16 bytes smaller. Raw [paired samples](evidence/medial-lid-benchmark/) include p95 and fixture metadata. The independent comparator rejects a deliberately changed unrelated binary byte. These timings describe CPU preparation/export, not hardware GPU performance.

All 55 actual browser tests passed at each of the root, alternate and exact Pages paths (165 tests). All 165 GLBs independently validate; 159 differ only in the prescribed inner eyelid tint, six are exact. All 66 project files are byte-identical. The actual Swift and Kotlin/JNI host tests pass and their 110 GLBs independently validate; 106 show only the intended tint change, four are exact. All 59 ordinary project files and 32 camera packets are byte-identical, and all 41 preview packets retain exact vertex positions/normals, index bytes, roughness and red with only permitted green/blue variation. The storage test's deliberately dangling link remains dangling with the same fixture-relative target in each independently owned scratch directory.

All 40 preview packets with corresponding static GLBs passed the independent packet/GLB comparator; the exact optimized desktop packer matches the Swift host's complete 23,969-vertex, 132,948-index packet byte-for-byte. The real software GLES renderer passes its camera, light, edit and repeat-frame checks. This does not establish iOS device rendering.

The diagnostic suite now includes five synthetic comparator tests covering a valid bilateral tint, unrelated binary modification, tint outside the medial margin, unacceptable channels or magnitude, and unchanged or unilateral input. All 58 Python diagnostic tests pass.

Both complete isolated native panel and keyboard walkthroughs passed. All 20 desktop GLBs validate independently; 16 differ only in the intended lid pigment and four are exact. All 48 desktop project snapshots are byte-identical. The tests include camera and lighting controls, morph and pose edit, undo/redo, save, resize, export, reopen, and guarded clean close.
