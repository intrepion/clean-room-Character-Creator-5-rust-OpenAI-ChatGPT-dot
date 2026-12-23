# Independent full-character paint texture visual comparison

This software rasterizer reads every material primitive of the original
character GLB, reconstructs its authored rig and optional expression
targets, and compares the original vertex pigment with the optional
texture-baked export. It samples the embedded PNG in linear RGB using
bilinear interpolation, checks alpha coverage, uses matching vertex
normal lighting and encodes the final sRGB pixels. The silhouettes and
foreground coverage must be exactly equal in both images.

The 10 views cover the neutral full character, neutral close-up at 35
degrees, two additional light/dark original skin palettes, two views of
a 95-degree bent-knee fixture, and the actual browser-exported closed-lid
base with mixed expression weights plus an imported elbow edit. In
every view, maximum absolute display-channel difference is one 8-bit
level and the mean difference is below 0.207 levels. All foreground
bilinear footprints used in these comparisons were opaque. The result
demonstrates preservation of the existing original look, not that the
original character has reached photorealism.

![Full character and close-up with matching original and texture-baked pigment](evidence/textured-character-static.png)

![Light original skin palette](evidence/textured-character-light.png)

![Dark original skin palette](evidence/textured-character-dark.png)

![ posed character skin, front and rear views](evidence/textured-character-pose.png)

![Closed-lid base with combined expression weights and elbow edit](evidence/textured-character-expression.png)

[Numerical per-view report](evidence/textured-character-visual.json).
The visual comparison is a development-only independent software test,
not an evaluation of the editor GPU, physical hardware, Blender import
or an artist's paint strokes. No production rendering/state/export
changes or additional shipping dependencies.

```sh
python3 graphics/validation/render_character_texture.py \
  character.glb character-textured.glb comparison.png
# For the rigged pose or expression-ready variants, respectively:
# --pose
# --expression
```
