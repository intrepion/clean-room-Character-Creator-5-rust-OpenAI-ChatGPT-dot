# Original lower-limb anatomical contours

The original leg cage used elliptical cross-sections. Bind-space relief
adds an anterior patella, tibial crest, slightly offset calf belly and
narrow Achilles contour, fading before the hip and toe junctions. The
same relief follows BodyMass and the existing leg-height transformation.
The original skin and garment anchors, mesh parts, palette and character
file format are unchanged.

![Previous (top) and refined (bottom) lower legs in fitted shorts](evidence/leg-relief.png)

The bilateral cross-section test rejected the old neutral knee (5.698 cm
anterior extent, less than the lower thigh's 5.798 cm). The new knee exceeds
the lower thigh by at least 3 mm, and the posterior calf exceeds the
specified depth while tapering toward the ankle. The test verifies
the original connected closed topology as well. All geometry tests,
including extreme morphs, skinning, outfits and presets, pass. Coverage is
508/508 body lines and 52/52 branch outcomes; all other floors remain.

Independent same-character tank/shorts static exports have identical
vertex counts and index arrays for all parts. 1,069 skin vertices and
507 shorts vertices move more than 0.1 micrometres, with maximum 9.654 mm
movement; all other part positions are exactly unchanged. Both files are
1,324,036 bytes, with zero errors or warnings from the independent GLB
validator. The visual change is clearest from the side; these are still
stylized contours, not measured real-human scans.

Both native input workflows, offscreen wgpu, Clippy, 42 actual browser
checks across both hosting routes, Swift/Kotlin JNI host and software GLES
pass. All 14 prior project snapshots remain byte-identical. Exact desktop
and mobile preview match: 24,315 vertices / 137,868 indices. Static/skinned
reconstruction within 0.132 micrometres and cross-native/Wasm within 0.12
micrometres, with zero errors or warnings in 34 browser and four mobile GLBs.

Three alternating batches on Omarchy, uninstrumented release CPU:
neutral scene 3.950 → 4.009 ms (+1.5%); common scene 5.194 → 5.277 ms
(+1.6%). [Raw results](evidence/leg-relief-benchmark/).
