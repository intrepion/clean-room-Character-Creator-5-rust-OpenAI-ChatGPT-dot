# Continuous upper chest contour

An independently inspected front/side diagnostic showed a transverse dip
and hard normal change between the bust and torso, visible through the
fitted shirt. The original center-front surface depth stepped inward at
the bust base, then outward above it. A test-first regression measured
that reversal (1.34 mm between adjacent rings) and initially failed.

A smooth, anterior-only sternum fill across the two existing parametric
surfaces makes the junction flow more continuously into the clavicles.
The test now passes for monotonically receding front depth (1 mm tolerance)
and bounded adjacent surface-normal changes. Original cage connectivity,
garment anchors, joint weights and save format remain unchanged. This
reduces the hard transverse line but does not make the mannequin
photorealistic.

![Previous and refined chest surfaces, front, oblique and side](evidence/upper-chest-refinement.png)

All geometry tests and coverage floors pass (body 449/449 lines and 48/48
branch outcomes; bust 192/192 and 6/6). Neutral static/rigged GLB outputs
have 24,073 vertices, match within 0.09 micrometres and independently
validate with zero warnings or errors.

Both 14-test Chromium routes, native panel/keyboard and offscreen wgpu,
Clippy, and actual Swift/Kotlin JNI host smoke passed. The posed browser
and mobile GLB pairs independently validate (zero warnings or errors),
with matching geometry within 0.15 micrometres. The desktop/GLB mobile
packet comparison is exact; software GLES draws both refined characters
and returns pixel-exactly from orbit. See [benchmarks](benchmarks.md#upper-chest-continuity).
