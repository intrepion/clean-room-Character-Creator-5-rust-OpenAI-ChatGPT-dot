# Original upper arm and forearm relief

The original neutral A-pose arms used elliptical cross-sections with
equal forward and backward depth. Modest bind-space anatomical relief
adds anterior biceps/forearm muscle contours, a shallower elbow crease,
and posterior triceps/elbow relief. It tapers to zero at the wrist
before the fixed hand atlas. This uses the existing ring vertices and
skin/garment anchor layout, with no new material, topology or dependency.
The visual difference is intentionally subtle, strongest from the side.
The sleeveless shoulder edge remains a distinct styling limitation.

![Before and after original arm depth refinement on the sleeveless outfit](evidence/arm-relief.png)

The test-first ring measurement fails on the original symmetric arm,
then passes on both arms after the refinement. The same test checks
closed connected neutral topology. All geometry tests and coverage
floors pass, including extreme morphs, posing, outfits and presets.
Body coverage is 451/451 production lines and 48/48 branch outcomes.
Sleeveless static GLB size is unchanged at 1,329,784 bytes; independent
static/skinned reconstruction matches 22,959 vertices to within
0.09 micrometres with zero validation warnings or errors. The eight
preset GLBs also pass validation and independently match.

Actual native panel and keyboard smoke, offscreen wgpu and Clippy pass.
Both Chromium routes pass 16/16 tests; actual exported static/skinned
pairs reconstruct within 0.14 micrometres. Swift and Kotlin host exports
match exactly, with 23,885 vertices and 135,432 indices in the shared
desktop/mobile preview, and the original GLES test renders changed
pixels then returns to identical front-view pixels. No native mobile
SDK/device verification is implied. See [serial CPU benchmarks](benchmarks.md#arm-surface-refinement).
