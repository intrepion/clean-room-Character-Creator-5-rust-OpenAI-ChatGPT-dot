# Original skin pigment bake for the experimental paint cage

This opt-in workflow transfers the same original skin palette and shared
bind-space vertex pigmentation used in the editor into a standard embedded
sRGB base-color PNG for the experimental unposed paint cage. It does not
add finished skin textures, pores, subsurface scattering, or a complete
character material system. The underlying rest cage remains uncut at the
eyes and mouth and is intended as an editing/baking starting point.

The new `export_tinted_cage` example evaluates the existing `nail_tints`
and skin palette on the original unposed cage. No duplicate color model
or platform-specific code is introduced. It adds only normalized RGBA8
vertex colors. The usual body/character/cage exports and edited project
format remain unchanged. Four actual ordinary static and rigged exports
remain byte-identical to the previous production source. Across 16
combined body/face presets the tinted cage preserves exact geometry,
normals, indices, UVs, and material. At the unchanged source skin anchors
of four corresponding normal editor exports, over 11,500 vertex pigments
per preset match exactly.

![Eight original procedural skin palettes baked to the same texture atlas](evidence/skin-bake-palettes.png)

The opt-in paint atlas preserves those color tuples through its seam
split. The bake rasterizes the original vertex pigment and material base
color *in linear RGB*, converts the result to sRGB, covers each vertex's
bilinear footprint and expands a four-texel padding band. The GLB embeds
an ordinary PNG as `baseColorTexture` and uses a white material factor;
vertex colors are removed from this derivative so the pigment is applied
only once. Original semantic UVs remain in `TEXCOORD_1`. The sampler is
linear without mipmaps to avoid claiming mip-safe padding at this stage.

![Independent software render of the same original unposed head cage, vertex pigment above and baked PNG below](evidence/skin-bake-comparison.png)

The render demonstrates equivalence of the color representations, not a
finished human face. The independent software renderer found a maximum
one-level difference per 8-bit output color channel in both views.

## Verification

Across 16 body/face presets plus all eight original palette selections:

- All 24 baked GLBs validate with zero errors or warnings; all 22,980
  triangles per file have covered texels. Geometry, normals, both UV
  channels and triangle order are exact across the bake conversion.
- The independent bilinear texture sampler checked each vertex, each
  triangle centroid and three near-corner samples per triangle (2,537,496
  samples total). Every footprint is fully opaque; maximum linear RGB
  component error 0.013475 and worst sample-group p95 0.002799. The PNG is
  deliberately 8-bit sRGB and not a magic recovery of subtexel detail.
- All eight palette PNG hashes are distinct. PNG sizes 70,244–96,012
  bytes, embedded GLB sizes 899,964–925,732 bytes. The regular exports do
  not grow as this is opt-in.
- Shared Rust geometry tests, strict Clippy and unchanged measured coverage
  floors pass including the new export. Seventeen developer Python tests
  pass, including color transfer, chart padding, raster interpolation and
  seam-corner correspondence. No new shipping dependencies or CI gates.

[Raw fixture reports](evidence/skin-bake-matrix.jsonl). The GLBs are
validated independently, but Blender import/paint, physical-device
rendering, mip-safe texture padding and artist approval remain unverified.

## Export and bake

Use the canonical neutral reference from [the experimental paint atlas](paint-atlas.md)
for consistent UV correspondence. In a scratch directory with new files:

```sh
cargo run --locked --release --manifest-path graphics/Cargo.toml \
  --example export_tinted_cage -- /path/to/edited.formwright /path/to/tinted.glb
python3 graphics/validation/paint_atlas.py /path/to/neutral.glb \
  /path/to/tinted.glb /path/to/paint-tinted.glb
python3 graphics/validation/bake_skin_texture.py /path/to/paint-tinted.glb \
  /path/to/paint-baked.glb --preview /path/to/skin.png
python3 graphics/validation/verify_baked_skin.py /path/to/paint-tinted.glb \
  /path/to/paint-baked.glb
```

These are explicitly optional static rest-cage derivatives, not a
substitute for the regular posed/skinned character workflow. The source
project, rest cage and tinted intermediate are preserved.

A matching bake can also be attached to an [editable morph cage](textured-morph-cage.md) without losing its shape targets.

A matching unposed static character can also receive the original cage UVs and baked texture through the [character skin atlas workflow](character-skin-atlas.md).

For extra coverage along unusually thin faces, the [rigged-character workflow](rigged-character-skin.md) describes the optional `--complete-footprints` bake.
