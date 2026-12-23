# Opt-in original textured editable morph cage

An original skin bake can now be attached to an editable shape cage,
without baking or losing its shape targets. The tinted rest export,
verified baked PNG and editable paint cage must share the exact base
positions, normals, triangle order, both UV channels and original palette
material. Different base shapes or palettes are refused rather than
silently reusing an incompatible texture. Nothing is overwritten.

The development utility appends the verified embedded sRGB PNG, sampler
and texture material to the existing editable GLB. Every original vertex
accessor, index, UV, shape target delta, target name and starting weight
remains byte-identical; the target moves the skin geometry beneath the same
texture coordinates. This is a convenient starting point for painting or
editing the original cage, not a claim that pigment has been separately
recomputed for every morphed endpoint. No normal editor export is changed.

Using the matching broad/angular base, four editable fields (ArmLength,
Height, JawWidth, ThighGirth) each preserve both independently evaluated
morph targets and the identical embedded 89,865-byte PNG. All four GLBs
independently validate with zero errors or warnings, and an independent
accessor comparison confirms exact base and morph data. A deliberately
mismatched balanced-neutral texture source is rejected before writing a
file. Blender import remains unverified on this host.

## Reproduce

Follow the [skin bake](skin-bake.md) and [paint atlas](paint-atlas.md)
workflows using the *same* original project and neutral cage reference for
all branches. Export an editable cage and convert it to a paint cage; bake
the matching tinted static cage as usual. Then:

```sh
python3 graphics/validation/attach_baked_skin.py \
  /path/to/paint-tinted.glb /path/to/paint-baked.glb \
  /path/to/editable-paint.glb /path/to/textured-editable.glb
python3 graphics/validation/verify_textured_morph.py \
  /path/to/editable-paint.glb /path/to/paint-baked.glb \
  /path/to/textured-editable.glb
```

The optional artifact contains a static original skin material plus editable
shape targets, not a complete textured/rigged/clothed character. It adds no
shipping code, asset dependency or release-gate changes.
