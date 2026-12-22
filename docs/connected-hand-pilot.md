# Original connected hand topology pilot

The prior rounded palm cap is replaced with a fixed mirrored palm atlas,
three shared interdigital webs, four tapered finger surface sockets and
a loop at the medial palm connected to a separate thumb. These are part
of the same skin surface, not disconnected primitives. The proportions
are authored in the neutral A-pose, with a round tapered tip and slight
finger divergence. Body morphs continue to preserve index connectivity,
and fitted clothing and hair share the updated neutral atlas.

![GLB-derived close-ups of connected hand from three angles](evidence/connected-hand-pilot.png)

The test-first plane-section regression distinguishes four separate fingers
and two sections through the thumb and palm on both hands. Existing welded
edge incidence, orientation, Euler characteristic, finite normal, and
extreme-morph surface tests pass. This is evidence of connected topology,
not a proof of no self-intersections or of deformation-ready edge flow.
Finger joints, nails, tendons, rig/weights, and refined palm creases remain
future work. Feet remain simple, closed forms.

Geometry coverage: body.rs 359/359 measured production lines and 28/28
reported branch outcomes, with existing gates maintained. Neutral and
variant complete character GLBs were independently validated with zero
errors or warnings (37,387 triangles each). The three views are CPU
diagnostics directly from the exported GLB, not Blender screenshots.
Regenerate with `python3 graphics/validation/render_diagnostic.py <directory> --hands`
using a neutral character GLB named neutral.glb. No new runtime dependencies.
