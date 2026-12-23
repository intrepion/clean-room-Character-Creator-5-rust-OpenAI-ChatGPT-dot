# Original skin roughness on the rig and expression export

The optional [original skin roughness map](skin-roughness.md) has now
been checked on the rigged and expression-ready character outputs as
well. The same canonical image is used, without moving its UVs,
recomputing weights, removing expression targets or changing the base
color. Every original mesh, accessory, node, material other than the
skin roughness properties, and existing embedded texture byte survives
the append operation.

The independent verifier and Khronos validator pass all 91 derived
GLBs: 24 neutral rigs, 36 posed rigs, 24 neutral expression rigs,
six posed expression rigs, and the actual closed-lid base expression
fixture. All 10,436,510 sampled bilinear footprints are opaque;
the sampled linear roughness range is 0.57647–0.68235. All source
geometry, target metadata, skeleton, skin and base-color PNG bytes are
exact. Combined with the prior 24 static cases this covers 115
independently validated roughness exports.

## Directional specular study

A separate opt-in software visualization adds a GGX dielectric
specular term to the existing identical diffuse comparison. It reads
the packed roughness green channel as **linear** data and preserves
the original scene and camera. This is a directional material
diagnostic, not a full PBR lighting or subsurface-scattering solution.

The eight views cover two original palettes, two poses of the same
deep knee bend, and combined eye expression plus imported elbow edit.
Silhouettes are identical; 54,969 of 412,485 foreground pixels change,
with maximum display-channel difference 11 levels on the dark palette
close-up. The light shift is intentionally modest and strongest near
the nose/forehead; this does not claim realistic measured reflectance.
The baseline no-specular comparison is independently byte-identical
on repeat.

![Neutral skin roughness comparison](evidence/skin-roughness-static.png)

![Dark original palette](evidence/skin-roughness-dark.png)

![Posed rig](evidence/skin-roughness-posed.png)

![Combined expression and elbow edit](evidence/skin-roughness-expression.png)

[Per-fixture and visual evidence](evidence/skin-roughness-rig-matrix.json).
All 36 developer tests pass, including linear-green sampling,
dielectric highlight behavior, and existing texture transfer checks.

Run the optional visual study by comparing the original textured and
roughness-added GLBs:

```sh
python3 graphics/validation/render_character_texture.py \
  character-textured.glb character-roughness.glb comparison.png \
  --roughness-study
# Add --pose or --expression as appropriate.
```

No normal export, runtime renderer, shipping dependency or release
gate changed. Hardware rendering, Blender import and artist approval
remain unverified.

For an optional smaller, pixel-identical GLB, see the [lossless texture packer](texture-packing.md).
