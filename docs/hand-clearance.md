# Original digit clearance refinement

The connected hand topology is retained, with two center finger transverse
half-widths adjusted from 9.5 mm to 7.4 and 6.9 mm for their narrower
authored palm sockets. Thumb half-width is adjusted from 13 to 11.5 mm:
the earlier center-finger-only change still intersected at the wide-mass,
narrow-shoulder extreme. Lengths, taper profile, socket loops, palm,
outer fingers, indices and UVs remain unchanged.

![Before and after original hand closeups](evidence/hand-clearance.png)

A test-first strict edge/interior crossing check failed on Balanced before
the fix, and failed on the compound mass/arm/shoulder extreme before the
thumb adjustment. Both synthetic detector cases and digit clearance now
pass for four body presets, eight mass/arm/shoulder corner combinations
and two simultaneous all-field extremes. Shared-vertex, coplanar and
boundary contacts are excluded; this is not a general collision guarantee.

Independent exported whole-cage checks retain 11,576 vertices and
22,980 triangles, identical indices and UVs. The four body presets
previously had 16, 16, 17 and 17 crossing pairs (Balanced, Longline,
Broad and Compact); now they have 0, 0, 1 and 1. The remaining Broad
and Compact pair is the identical pre-existing foot pair (19603, 19727),
not a hand issue. Exactly 320 rest cage positions changed; maximum
displacement 2.73 mm. The static and skinned visual body exports also
retain every non-hand primitive byte-for-byte; 72 attached fingernail
positions change by at most 1.18 mm, with unchanged skin joint weights.
The existing Kotlin host posed-hand fixture independently drops from
17 strict hand crossing pairs to zero, not proof for every possible pose.

Full geometry tests, strict Clippy, and all source coverage floors pass;
body coverage is now 625/625 lines and 74/74 branches. The twelve new
standalone cage/static/rigged GLBs validate without errors or warnings.
Browser root and subpath smoke both pass all 48 tests; all 44 prior
project files stay byte-identical, all 106 GLBs retain their indices and
non-hand primitive attributes, and all 106 independently validate. Swift/Kotlin host
and isolated software GLES workflows passed. The 52 mobile project
snapshots and 28 cameras remain byte-identical; all 98 mobile GLBs retain
fixed primitive topology and unchanged non-hand primitive attributes,
with zero independent validator errors or warnings.
No physical GPU, device or Blender claim. Both actual isolated native panel and keyboard workflows, renderer and
desktop tests and strict Clippy passed. All 44 project artifacts are
byte-identical; the 16 native GLBs change only the allowed skin and nail
attributes, with unchanged material/index/other primitives. All 16
validate without errors or warnings.
