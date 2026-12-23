# Optional original fine skin pigment variation

This development-only experiment adds subtle, deterministic broad and
millimetre-scale variation to the existing baked original skin pigment.
It evaluates bounded continuous 3D lattice noise in canonical bind
space rather than the paint UV coordinate space. Coincident physical
points receive the same analytic color factors, independently of their
chart or the selected skin palette. The 2048 atlas does not resolve
physical skin pores; this is deliberately not a pore-normal map or a
claim of realistic skin.

The canonical reference is SHA-256 matched before applying the field.
The lossless PNG replacement is performed in linear RGB; the original
alpha coverage, material factors, geometry, morph targets, joint
hierarchy, inverse bindings, and every other buffer view retain their
original content. The existing baked base image is replaced, not
duplicated. The tool chooses an exact indexed PNG if its unique
RGBA values fit a palette of at most 256 entries and it reduces the
size. It decodes and verifies every indexed pixel before accepting it;
otherwise it uses ordinary RGBA PNG.

## Evidence

- The canonical field ranges from 0.96485 to 1.03603 in linear
  pigment multiplier. 105,729 independent bilinear samples pass with
  maximum factor error 0.01648. The maximum factor spread across
  2,131 coincident-vertex groups is 0.01670, reflecting finite atlas
  rasterization/interpolation, not perfectly seamless artist review.
- All 26 actual derivative GLBs (24 static body/face and pigment
  combinations, a posed rig and a mixed-expression rig) pass the
  independent Khronos validator. Original geometry, expression and rig
  bytes, and all non-base-image views are exact; alpha remains exact.
  All decoded image pixels match the intended linear-color operation.
- The lossless indexed fallback makes 23 of the 26 new PNGs smaller,
  reducing their aggregate bytes from 15.905 MB to 11.950 MB, with
  identical decoded pixels. Individual texture images range from
  245,145 to 712,805 bytes. The original 26 smooth base PNGs total only
  2.315 MB. The appearance effect is subtle, so the added cost does not
  justify enabling this by default; it remains an opt-in study.
- Eight full-character software views covering neutral, dark palette,
  knee pose and mixed expression have identical silhouettes, maximum
  display-channel change of three levels and worst mean change of
  0.372 levels. The actual indexed neutral render is byte-identical to
  the direct RGBA result. All 40 developer Python tests pass.

![Neutral original and optional pigment variation](evidence/skin-pigment-variation-static.png)

![Dark original palette](evidence/skin-pigment-variation-dark.png)

![Bending with the same paint coordinates](evidence/skin-pigment-variation-posed.png)

![Combined expression and elbow edit](evidence/skin-pigment-variation-expression.png)

[Independent sample and image comparison report](evidence/skin-pigment-variation-matrix.json).
The overall model still has stylized facial features; the comparison
demonstrates the modest texture effect, not photorealism. Renderer
runtime, physical hardware, Blender import and artist acceptance are
not claimed.

## Reproduce

Use the same canonical balanced-neutral original paint cage as the
existing paint workflow, and the matching character's verified cage,
atlas and baked inputs.

```sh
python3 graphics/validation/skin_mottling.py \
  canonical-paint.glb pigment-field.npz
python3 graphics/validation/verify_skin_mottling.py \
  canonical-paint.glb pigment-field.npz
python3 graphics/validation/attach_skin_mottling.py \
  canonical-paint.glb paint-tinted.glb pigment-field.npz \
  character-atlas.glb paint-baked.glb character-textured.glb character-varied.glb
python3 graphics/validation/verify_skin_mottling.py \
  canonical-paint.glb pigment-field.npz --original character-textured.glb \
  --changed character-varied.glb
```

No default export, production material or shipping dependency changes.
