# Original eyelid margin and crease

The original eyelid annulus now has subtle bind-space periocular shading.
The upper inner edge has a little more occlusion than the lower edge,
and a soft crease blends outward across the existing upper lid. The
outermost row retains the exact underlying skin multiplier; palette,
pose, topology, eye opening, file format and material count are unchanged.
This is not a separate eyelash mesh or cosmetics layer.

![Before/after close-up with original iris detail and a softer eyelid margin](evidence/eyelid-shading.png)

A test-first fixture failed on the uniformly shaded prior lid, then passed
after the margin, crease, bounds and periodic UV seam were established.
All geometry tests and coverage floors passed (scene 741/741 lines,
60/60 branch outcomes). The exact neutral GLB pair independently matches
23,883 vertices to 0.09 micrometres, with zero warnings or errors. Both
GLBs have exactly the same size as the preceding iris-detail stage.

Both 14-test Chromium routes, actual native panel/keyboard, offscreen
wgpu, Clippy and Swift/Kotlin host smoke passed. Actual browser and mobile
posed export pairs validate with zero errors/warnings and reconstruct
within 0.15 micrometres. Mobile preview exactly matches the desktop
packer and GLB; software GLES neutral/edited and repeat-frame checks pass.
See [measured release CPU benchmarks](benchmarks.md#original-eyelid-margin).
