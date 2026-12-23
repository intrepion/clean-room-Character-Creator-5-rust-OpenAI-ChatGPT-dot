# Opt-in paint atlas and skin texture for the static character

The original cage paint coordinates can now be carried to the actual
exported character, including the subdivided garment boundaries and eye
and mouth openings. The normal static and rigged editor exports remain
unchanged. This is a development workflow for a **static, unposed**
character, not an automatic texture transfer between different body
shapes or a textured animated runtime.

The transfer locates each cut skin triangle inside its original cage
triangle. It tests all three corners in physical and original semantic
UV space, rejects extrapolation beyond a bounded rounding tolerance,
and prefers the containing face over its nearly coplanar neighbor.
The seam-split coordinates use the source cage triangle's barycentric
interpolation. Original position, normal, pigment and semantic UV
remain unchanged at every triangle corner. The original paint islands
have the same placement; only the cut skin primitive gains new UVs and
the necessary seam vertex duplicates. All other material primitives
remain unchanged, including eyes, eyelids, lips, clothing, hair and nails.

A second opt-in utility embeds the matching verified original pigment
bake. It replaces only the skin material with the white-factor sRGB PNG
material and removes the skin vertex pigment, avoiding double tinting.
It refuses mismatched palettes, geometry, or unpainted bilinear
footprints before creating the result. Other primitive attributes,
indices and materials are retained exactly. The sampler is linear
without mipmaps; this is not yet a general-purpose mipmapped production
texture atlas or an artist-painted seam acceptance result.

## Evidence

On Omarchy, the 16 original body/face combinations and all eight
original skin palettes produced 24 unposed characters and 48 derived
GLBs (UV-only and textured). The independent Khronos validator reported
zero errors and zero warnings for all 48. A separate comparator examined
every original skin triangle corner and all other primitives; a reverse
lookup in paint UV space reconstructed the corresponding surface at
a maximum component error of 0.409 micrometers. A separate intersection
test checked 12,332,062 potential UV triangle pairs across 598,592
triangles, with no intersections above 1e-12 normalized UV area; the
maximum residual intersection was 5.48e-14. Tiny triangles inherited
from the clipped opening mesh remain tiny in UV space, rather than
changing the actual shape to improve atlas packing.

All 2,751,384 sampled vertex, centroid and near-corner bilinear
footprints were opaque, and the maximum absolute linear RGB channel
difference versus the original pigment was 0.013475 (limit 0.02).
The transferred atlas and textured export independently preserved
exact geometry/accessor data, and the embedded PNG matched the original
cage bake byte for byte. Full textured GLBs were 1,614,980–1,640,764
bytes; a repeat of the neutral pair was byte-identical. A wrong
body shape and wrong palette were refused without producing output.

[Per-fixture reports](evidence/character-skin-atlas-matrix.jsonl).
The audit's chart component bounding boxes may overlap when cutting
splits a single original island into disconnected pieces; the actual
triangle intersection metric is the relevant check. Blender import,
user-created paint strokes, posed/rigged transfer, and real hardware
rendering have not been verified by these experiments.

## Reproduce

Use the same unposed input project for the ordinary static character,
[tinted cage, paint atlas and skin bake](skin-bake.md):

```sh
cargo run --release --locked --manifest-path graphics/Cargo.toml \
  --example export_character -- project.formwright character.glb
python3 graphics/validation/transfer_skin_atlas.py \
  tinted.glb paint-tinted.glb character.glb character-atlas.glb
python3 graphics/validation/verify_character_atlas.py \
  character.glb character-atlas.glb paint-tinted.glb
python3 graphics/validation/audit_paint_atlas.py character-atlas.glb
python3 graphics/validation/attach_character_skin.py \
  character.glb character-atlas.glb paint-tinted.glb paint-baked.glb \
  character-textured.glb
python3 graphics/validation/verify_textured_character.py \
  character-atlas.glb paint-baked.glb character-textured.glb
```

Existing files are never overwritten. The tools reuse the prior
development-only numerical and image dependencies; no additional
shipping dependencies or release-gate changes are introduced.

The [rigged character variant](rigged-character-skin.md) extends the same transfer to the authored joint hierarchy with original bind weights and a matching texture.
