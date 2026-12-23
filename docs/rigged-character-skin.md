# Opt-in skin atlas on the editable original rig

The [static character UV transfer](character-skin-atlas.md) now also
accepts the original 37-joint rigged export. It uses its undeformed
bind geometry, not the geometry after posing. Skin UV seam duplication
preserves original position, normal, semantic UV, joint indices and
weights at every triangle corner. All other primitives retain exact
attribute and index buffers. The existing joint hierarchy, current
node transforms and inverse bind matrices are retained exactly.

A matching original bake replaces only the skin primitive's vertex
pigment and skin material base color. The texture remains attached
when the original rig moves; it is not a pose-specific image.
The remaining character materials continue using their existing
representation. The [expression-ready variant](textured-expression-rig.md) explicitly
preserves its three authored eyelid/lash targets as well.

## Thin-face texture coverage

The initial skin bake sampled its original cage faces and their near
corners. Some additional samples on cut faces in the posed character
exposed a missing bilinear footprint along an unusually thin atlas
triangle. The attachment tool refused these outputs, rather than
silently creating an artifact with incomplete pigment.

The opt-in `--complete-footprints` flag for `bake_skin_texture.py`
fills missing texels whose centers are within sqrt(2) texels of an
original triangle, evaluating the pigment at the closest point on it.
This distance bounds the centers participating in a bilinear sample.
Existing occupied texels are untouched, and the original eight-texel
chart gutter is unchanged. In two original bind shapes the correction
adds 107 opaque texels apiece while preserving all 1,785,025 previously
opaque texels byte for byte. The old default bake remains byte-compatible.
This does not claim artist-painted seams or mip-safe padding.

## Evidence

- All 24 neutral rigged body/face and palette combinations use the exact
  same skin positions, normals, pigments, indices and both UV channels
  as their validated static counterparts. All 48 neutral atlas and
  textured GLBs pass independent Khronos validation.
- 36 distinct posed arm/hip/knee/clothing fixtures from the original
  clearance matrix independently pass with the completed-footprint
  bake. The two underlying rest cages are matched by exact exported
  bytes, not by the pose name. All 72 posed atlas/textured GLBs and both
  complete cage bakes independently validate with zero errors/warnings.
- Independent inverse-bind skinning reconstruction checks 2,644,352
  triangles across the 60 neutral and posed characters against the normal
  static snapshots. Maximum position component deviation from the
  ordinary snapshot is 0.222 micrometers and maximum normal component
  error is 1.95e-7. Original and texture-seam-split reconstructions are
  exactly equal at every corner, including another 45-degree imported
  elbow rotation for all 60 fixtures, and knee rotation for the 24
  neutral fixtures. The deliberate changed elbow-joint mutant is
  rejected (34.9 mm deformation difference).
- A separate numerical sampling comparison checks 6,882,048 opaque
  bilinear footprints with maximum linear RGB component error 0.013475.
  All other primitive buffers, rig transforms and original embedded
  texture bytes match exactly. The posed atlas audit has no strict
  UV overlaps above 1e-12 across 18,572,292 candidate triangle pairs.
- Textured rigged artifacts range from 2,186,172 to 2,316,100 bytes.
  The existing static atlas and static textured neutral export remain
  byte-identical. All 27 developer Python tests pass.

[Per-fixture results](evidence/rigged-character-skin-matrix.jsonl).
These are independent offline GLB computations, not Blender import,
a physical-device rendering test, or a final realistic character.

## Reproduce

Use the same edited project for the original rigged export and its
matching original rest cage:

```sh
cargo run --release --locked --manifest-path graphics/Cargo.toml \
  --example export_rigged -- character.formwright rigged.glb
# Export tinted.glb and paint-tinted.glb as described in skin-bake.md.
python3 graphics/validation/bake_skin_texture.py \
  paint-tinted.glb paint-baked.glb --complete-footprints
python3 graphics/validation/transfer_skin_atlas.py \
  tinted.glb paint-tinted.glb rigged.glb rig-atlas.glb
python3 graphics/validation/attach_character_skin.py \
  rigged.glb rig-atlas.glb paint-tinted.glb paint-baked.glb rig-textured.glb
python3 graphics/validation/verify_textured_character.py \
  rig-atlas.glb paint-baked.glb rig-textured.glb
# Export the ordinary static snapshot of the same edited project:
python3 graphics/validation/verify_textured_rig_pose.py \
  character.glb rigged.glb rig-textured.glb --edit "Left elbow"
```

No normal editor export, runtime dependency, deployment or CI gate changes.
