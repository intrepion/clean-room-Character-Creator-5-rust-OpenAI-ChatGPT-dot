# Editable fixed-index shape cage export

The rendered character uses clipped facial apertures and independently
attached surfaces. Cutting the eyes/mouth can change its display vertex
count across morphs, so a rendered GLB is not a safe arbitrary
shape-key base. The original connected, unposed body cage instead has
fixed indices and UVs. A separate opt-in export now writes that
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

In the browser, open **Editable shape cage (experimental)** in the
project controls, select a shape field, and choose **Export shape cage
GLB**. On desktop, select the shape using the panel label or Tab, then
choose **CAGE/X** or press X. The desktop exporter writes a separate
`.Field.cage.glb` file and refuses to overwrite it. Neither path
changes the selected field, reference preview, saved project, ordinary
GLBs or history. The mobile app sources also offer an explicit Shape cage action for the selected body or face field; device-side verification is pending.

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


## Editor verification

Browser model tests exercise each of the 25 fields and invalid-index
rejection with the current working project (including reference preview).
The real browser workflow exports the selected jaw and thigh cages at
both site root and Pages subpath, checks target names and zero weights,
and confirms the project/static/rigged/expression exports are unchanged.
All 45 tests passed at each path (plus one targeted check); all 128
previous project and GLB files remain byte-identical. The new cage
exports are identical across the two hosting paths, with no validator
errors or warnings. Model source coverage is 105/105 lines and 8/8
branches. Native session/panel tests cover separate export, invalid
overwrite, unchanged state and history, and the new button hit area.
No new runtime dependencies or storage format changes.

The isolated native panel and keyboard workflows both pass, including
X / CAGE button, non-overwriting repeat, and full save/reload/close
regressions. All 38 prior project files and 12 ordinary GLBs are
byte-identical. Both 1,203,844-byte Height cage exports are identical
to each other and the independent CLI on the exact reopened fixture,
with zero validation errors and warnings. Session coverage 246/246
lines, 20/20 branch outcomes; panel 573/573 lines, 104/104 branches.

![Native editor with selected Height field and CAGE/X button](evidence/native-shape-cage.png)


## Mobile host bridge

The explicit bounded `fw_export_cage` ABI is independent of regular
export kinds. Swift and Kotlin session adapters expose it; device
document-picker integration is described below. Host tests check all 25
indices, null handles, invalid indices and unchanged ordinary
exports/undo. On Omarchy, both language host smoke tests produce
byte-identical jaw and thigh cages. All four pass the Khronos validator
without errors or warnings. The same browser and native fixtures have
identical JSON, indices and UVs; maximum position difference is 39.2 nm
at the base and 14.91 nm in target deltas, with unit-normal differences
below 2.15e-6 and 5.97e-7, respectively. All previously emitted mobile
host project, GLB, preview and camera files are unchanged. Authored ABI
source coverage is 156/156 lines, 36/36 branches; preview 57/57 lines
and 30/30 branches. No physical iOS/Android application or
document-provider verification is claimed.


## Mobile document picker

In either mobile editor, select a body or face field, choose Shape
cage, and confirm the description of the unposed rest mesh. Appearance
and pose selections are rejected. The confirmation captures the field
index rather than reading the current selector after returning from
the Files app. Android preserves the pending field alongside its
document operation across activity recreation; canceled operations
are cleared and invalid requests do not open a destination for writing.
iOS creates a separate temporary export file, then uses the existing
Files picker and cleanup path. Project and ordinary GLB exports remain
separate.

The Android document callback previously rejected expression export
operation 5 even though the button offered it. The accepted range
now includes expression and cage, and a host-tested document dispatcher
explicitly separates project-copy, static, rigged, expression and
cage bytes from the preview ABI and rejects unknown/invalid requests.
Kotlin's new regression fails without the dispatcher and passes with
it, including both cage targets, expression, project copy, invalid
fields/kinds and exact dirty-state/undo behavior. Both full Swift and
Kotlin host tests pass; all 207 previous outputs (46 project, 92 GLB,
41 preview, 28 camera) are byte-identical. Swift app sources parse.
Android SDK and Apple SDK builds, activity recreation and Files UI
remain unverified on this Linux host; no emulator/device claim.

The integrated browser build including the inherited transactional
save protections passed 50 tests at the site root and 50 at the Pages
subpath; every one of the 132 direct browser project and GLB outputs
is byte-identical in the corresponding integrated build.
