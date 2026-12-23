# Original expression-ready character with opt-in skin texture

The [rigged character skin atlas](rigged-character-skin.md) also supports
the separately authored expression-ready export. Eyes open, Eyes closed
and Alert remain three independently editable targets, with their exact
names, starting weights and position/normal deltas.

The original skin has implicit-zero expression accessors. Their counts
are updated for the paint seam vertex duplication, without storing
unnecessary zero arrays. The original eyelid and upper lash primitives
keep their exact nonzero target buffers; the other implicit-zero target
accessors remain unchanged. The 37-joint hierarchy, rest mesh attributes,
weights, inverse binds, authored pose and other materials are retained.
The matching baked skin pigment is attached only to the skin primitive.
The exporter verifies the original target count, names and supported
accessor layout before writing, and refuses arbitrary morph layouts
instead of guessing how to transfer their targets.

## Verification

31 original expression rigs: 24 neutral body/face and palette fixtures,
six mixed arm/hip/knee poses, and the actual closed-lid base exported by
the browser's current expression interaction test. All 62 atlas and
textured GLBs independently validate with zero errors and warnings.

Independent skin reconstruction compares 1,371,304 triangles against
ordinary static snapshots, including the saved pose, with a maximum
position component error of 0.215 micrometers. For each character, five
expression weight combinations (three individual endpoints and two
mixed weights) were reconstructed both with the authored skeleton and
with an additional imported 45-degree elbow rotation. All 310
comparisons found zero position or normal difference between the
ordinary and textured expression rigs. Only eyelids and lashes respond
to the expression weights. A closed-lid base legitimately has no
additional movement at the matching closed target. A deliberate
10 mm delta mutation is rejected by the independent reconstruction.

All 3,554,464 sampled linear color footprints are opaque with maximum
component error 0.013475. The full textured artifacts are
2,228,384–2,358,048 bytes. The ordinary non-expression texture workflow
produces identical bytes on repeat, and all 30 developer Python tests
pass. No production renderer, normal export, shipping dependency or
release gate changed. Blender import and artistic approval remain
unverified.

[Per-fixture evidence](evidence/textured-expression-matrix.jsonl).

## Reproduce

Export the same edited project using the existing expression-ready
example; follow the [complete-footprint skin bake](rigged-character-skin.md)
for its matching bind cage.

```sh
cargo run --release --locked --manifest-path graphics/Cargo.toml \
  --example export_expression_rigged -- character.formwright expression.glb
python3 graphics/validation/transfer_skin_atlas.py \
  tinted.glb paint-tinted.glb expression.glb expression-atlas.glb
python3 graphics/validation/attach_character_skin.py \
  expression.glb expression-atlas.glb paint-tinted.glb paint-baked.glb \
  expression-textured.glb
python3 graphics/validation/verify_textured_character.py \
  expression-atlas.glb paint-baked.glb expression-textured.glb
# Export the ordinary static snapshot of the same input project first:
python3 graphics/validation/verify_textured_expression.py \
  character.glb expression.glb expression-textured.glb
```

A separate [full-character software visual comparison](textured-character-visual.md) checks the optional texture output against its original vertex-pigment representation.
