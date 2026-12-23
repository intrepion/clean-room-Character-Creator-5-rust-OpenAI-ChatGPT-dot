# Original fitted sleeveless armholes

The first sleeveless shirt used the same lateral sleeve-height cut as
the other tops. That left visible fabric flaps protruding across both
upper arms. A dedicated mirrored, continuous neutral-space side cut now
narrows around the arm roots and broadens over the shoulder and torso.
The same shared-edge interpolation keeps the top and skin anchored
through pose and morph changes. It does not add a mesh or material.

![Sleeveless shoulder flap before and fitted armhole after](evidence/tank-armhole.png)

The regression first failed on the earlier outer fabric extent
(238 mm from center) and now requires no protruding cloth below the
shoulder. Four separate welded boundary components must remain: neck,
left armhole, right armhole and bottom hem. An intermediate narrow
cut merged the neck and armholes; the final cut keeps both shoulder
straps joined, instead of accepting only a pixel improvement.
The existing topology, morph/pose attachment and 12 preset/outfit
checks pass. Outfit coverage is 214/214 production lines and 24/24
branch outcomes. The other outfits' checked static and rigged exports
remain exactly byte-identical.

Sleeveless neutral static GLB decreased from 1,329,784 to 1,323,880 bytes
(103 fewer vertices); zero warnings/errors and independent reconstruction
of 22,856 vertices within 0.09 micrometres. Both actual Swift and Kotlin
host exports (project, static, skinned and preview) match exactly and
match the independently exported native shape. The expanded GLES host
test verifies a changed tank frame, orbit and exact return-to-front.
This is still a fitted surface pilot, not cloth simulation or native
mobile app/device verification.

An independent static GLB comparator verifies cross-target topology,
materials, attributes and bounded floating point error. A deliberately
mutated position must be rejected. Example:
```sh
node graphics/validation/compare_static.mjs native.glb browser.glb
```

Both final Chromium routes pass all 16 checks including outfit selection,
undo, redo and reload. Their tank exports have identical indices,
integer colors and materials against the native artifact; maximum
absolute position error is 0.06 micrometres and maximum normal component
error is 2.15e-6. Deliberately changing a vertex by 1 cm produces a
nonzero comparator failure. Native isolated panel/keyboard checks
exercise the actual tank and undo to the same viewport pixels.

Offscreen wgpu and desktop Clippy pass; the actual native desktop
packer matches the shared tank preview exactly (22,856 vertices,
129,150 indices). [Serial CPU benchmark](benchmarks.md#fitted-tank-armholes)
uses a new optional neutral tank fixture and the same old/new harness.
