# Original closed-mouth expression pilot

The new signed Smile / frown control is independent of jaw, mouth width,
eye aperture and all other shape and pose controls. At the extremes, the
same original quadratic curve raises or lowers each lip corner by up to
6 mm in the neutral reference, while keeping the middle of the mouth
anchored. The surface relief follows the curve; a subtle cheek plane
change accompanies it. This is a stylized pilot, not a full facial
animation rig, open mouth, teeth, tongue, or photorealistic sculpt.

![Frown, neutral and smile from front and three-quarter views](evidence/smile-expression.png)

The test-first geometry regression verifies opposite signed corner
movement, stable middle, finite export and unchanged topology. The
v7 project format adds two bytes only when Smile is nonzero; exact legacy
formats and replay checkpoints survive reset. Undo, redo, reference view
and the independent proportion presets use the same shared engine.

Core coverage 288/288 lines and 60/60 branches, CLI 97/97 and 36/36,
geometry facial surface 208/208 and 10/10, scene 746/746 and 60/60;
all previous coverage floors pass. The actual isolated native viewport
(panel and keyboard), browser (19 checks at each hosting path), Swift
and Kotlin/JNI host adapters, and independent static/skinned GLB exports
passed; browser static/skinned pairing reconstructed 23,883 vertices
within 0.087 micrometres. Existing mobile export fixtures are byte-identical.
Native mobile SDK/device verification remains pending.

The mobile preview matches the desktop renderer's exact native packet
(23,883 vertices, 135,420 indices); software GLES draws a changed expression
and an identical returned orbit frame. Native and browser static GLBs
match topology, indices and colors, with positions within 0.12 micrometres.
The Khronos validator reports zero errors/warnings on tested exports.
[CPU benchmark](benchmarks.md#closed-mouth-smile-and-frown-controls):
common scene 4.979 to 5.041 ms (+1.3%), no new dependencies.
