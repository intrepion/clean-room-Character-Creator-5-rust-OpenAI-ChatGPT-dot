# Editable fixed-index shape cage export

The rendered character uses clipped facial apertures and independently
attached surfaces. Cutting the eyes/mouth can change its display vertex
count across morphs, so a rendered GLB is not a safe arbitrary
shape-key base. The original connected, unposed body cage instead has
fixed indices and UVs. A separate opt-in developer export now writes that
cage with two glTF morph targets for a chosen shape field: independently
evaluated minimum (-1000) and maximum (+1000), relative to the current
base shape. Both initial weights are zero. This does not replace the
ordinary rendered or skinned GLB, nor imply Blender import testing.

![Independent software diagnostics of the rest cage endpoints](evidence/cage-jaw-endpoints.png)

The cage is intentionally unposed and unclothed, with no clipped facial
apertures, visible eyes, hair, garments, separate nails or skin rig.
The targets contain POSITION and NORMAL deltas and share identical
indices and UVs. Use one endpoint independently; blending both
endpoints or fields need not reproduce the nonlinear editor exactly.
The selected shape field and the saved character remain unchanged.

For example, from the repository root:

    cargo run --manifest-path graphics/Cargo.toml --locked --example export_cage_morph -- character.formwright JawWidth editable-jaw.glb

Names use Rust morph names, case-insensitively (for example JawWidth,
BodyMass, ThighGirth). The exporter refuses an existing destination
and rejects an unknown field before writing. The normal static, rigged
and expression exports remain separate.

The test-first regression rejected the missing API, then passed.
All 25 authored fields support stable endpoint topology. An independent
Node script compares the target base and each reconstructed endpoint to
separately exported ordinary body cages, including every position,
normal, index and UV. The jaw example's 11,576 vertices and 68,940
indices are exact; position deltas reconstruct exactly in f32,
max normal error 3.0e-8 and 6.0e-8 at an endpoint base (unit normals,
not metres). Ordinary base GLB remains byte-identical.
The complete regular pair is 1,203,772 bytes; starting at an endpoint
uses implicit zero delta data for that endpoint, 925,760 bytes.
All five validated files have zero Khronos validator errors/warnings.
No additional runtime dependencies, no serialization change, and no
physical GPU or Blender import claim.

Full geometry tests and strict Clippy pass, with measured source
coverage 284/284 lines and 30/30 branches in the geometry library,
scene 1,551/1,551 lines and 148/148 branches; all other geometry floors
remain unchanged. Four prior static face variants and a compound
thigh/hip/knee pose's static and rigged exports are byte-identical.
The prior compound-pose expression GLB also remains byte-identical.
