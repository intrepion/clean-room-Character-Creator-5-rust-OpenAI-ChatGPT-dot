# Optional original skin roughness experiment

The initial skin material has been uniformly rough at 0.66. This
development-only material study introduces a deterministic, subtle
nonmetallic roughness field based on the canonical original bind-space
coordinates, with lower roughness at the nose/forehead and slight broad
variation on the cheeks and body. The same paint topology is retained
across the original face/body presets and skin pigments.

The map is a separate 2048 PNG, packed as glTF's linear
`metallicRoughnessTexture`: green is roughness, blue is zero metallic.
The skin roughness multiplier becomes 1 so the packed scalar is not
multiplied by the previous 0.66 again. No sRGB transfer is applied to
this data map. The optional attachment verifies compatible paint
coordinates, index layout, pigment bake, and original character texture
before adding one image. All original mesh, rig, base-color PNG and
accessor bytes remain exact; other materials do not change.

The canonical map covers 1,785,132 opaque texels; all 105,729 independent
reference samples pass with maximum scalar interpolation error 0.00630.
It is 300,129 bytes. All 24 original unposed body/face and skin-palette
textured characters validate with zero errors and warnings. The independent
comparison confirms exact original geometry/base-color texture bytes and
opaque bilinear roughness samples across each actual skin mesh.
[Per-character map and sample evidence](evidence/skin-roughness-matrix.json).
The 33 developer tests pass. This is a bounded procedural material
study, not photorealistic skin, measured human reflectance, a new runtime
shader, or a verified Blender/physical GPU import. The [rigged and expression roughness verification](skin-roughness-rig.md)
adds 91 more original exports and independent directional-specular views.

## Reproduce

Choose the canonical balanced-neutral original paint cage (same paint
atlas as the [original UV workflow](paint-atlas.md)) and an existing
verified textured static character with its matching intermediates:

```sh
python3 graphics/validation/skin_roughness.py canonical-paint.glb roughness.png
python3 graphics/validation/attach_skin_roughness.py \
  canonical-paint.glb paint-tinted.glb roughness.png \
  character-atlas.glb paint-baked.glb character-textured.glb character-roughness.glb
python3 graphics/validation/verify_character_roughness.py \
  character-textured.glb character-roughness.glb roughness.png
```
