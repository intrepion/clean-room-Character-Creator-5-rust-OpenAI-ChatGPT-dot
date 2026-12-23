# Original iris detail

The former eye material was a flat-color globe band with separately
modeled pupil and sclera. A periodic radial color multiplier on the
existing iris UVs adds original fine stroma fibers, slightly warmer inner
regions, and a darker limbal ring. The band remains the same welded sphere
geometry, shares exactly the same palette and pose transforms, and uses
the renderer's existing quantized vertex color path. There is no
photograph, texture download, extra primitive, vertex stride or dependency.

![Original iris color refinement before and after, three angles](evidence/iris-detail-pilot.png)

The close-up diagnostic reveals the darker contour and radial color
variation. Test-first material coverage confirms that the new iris
tint exists, and verifies radial variation, darker outer band, periodic
seam, bounded RGBA, and identical per-vertex tints under recolor and pose.
All eye and geometry regression tests passed (scene 730/730 lines,
60/60 branch outcomes, all previous floors). The actual static and
skinned GLB pair independently validates with zero warnings/errors
and matching 23,883 vertices to 0.09 micrometres. This is still stylized
iris shading rather than physically based cornea or photorealistic eyes.

Both Chromium 14-test routes, actual native panel and keyboard, software
wgpu and Clippy passed. Actual Swift and Kotlin/JNI packet and GLB tests,
exact desktop packer comparison and software GLES draw passed; the browser
and mobile posed GLB pairs reconstruct within 0.15 micrometres and have
zero validation warnings/errors. Both static and rigged neutral exports
grow 2,120 bytes due to the quantized color channel metadata and payload.
[Benchmarks](benchmarks.md#original-iris-radial-shading) measure CPU cost.
