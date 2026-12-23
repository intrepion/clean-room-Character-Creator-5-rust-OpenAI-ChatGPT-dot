# Optional lossless character texture packing

The optional original textured character exports use standard PNG
images. A developer-only packer now chooses the smaller of the existing
PNG and an exact indexed encoding when its distinct RGBA colors fit a
256-entry palette. It does not quantize, resample or alter any pixels.
If the whole GLB would not become smaller, it refuses to create a new
file. Existing outputs are never overwritten.

The GLB continues to use ordinary PNG textures, with unchanged materials,
color spaces, samplers, geometry, skin weights, expression targets,
accessors and non-image buffer-view bytes. The independent verifier
decodes every input and output RGBA pixel and compares all non-image
data. No new runtime dependencies or default export paths are involved.

## Evidence

All 115 originally verified roughness-map GLBs (24 static, 60 rigged and
31 expression-ready, including posed variants) pass independent
Khronos GLB validation after lossless packing. Across their two images
each, all 964,689,920 decoded pixels match exactly. Every original
non-image buffer view and material/rig/target accessor description
matches; aggregate artifact size decreases from 281,420,824 to
271,940,456 bytes, saving 9,480,368 bytes. Individual files save
76,508–84,888 bytes.

An independent directional-specular raster comparison on the neutral,
deep knee and mixed-expression cases confirms all 287,049 foreground
pixels in six views are identical. All 43 numerical developer tests
pass, including indexed alpha preservation, rejection of non-original
input, and refusal to emit a no-benefit package.

[Per-artifact and visual reports](evidence/texture-packing-matrix.json).
This is an optional compact representation of the already verified
material experiments, not a new renderer, physical-device test or
Blender import claim.

```sh
python3 graphics/validation/compact_character_textures.py \
  character-textured.glb character-compact.glb
python3 graphics/validation/verify_compact_character.py \
  character-textured.glb character-compact.glb
```
