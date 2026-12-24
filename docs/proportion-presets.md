# Original editable starting proportions

The same bounded sixteen shape values now have four original starting
combinations: Balanced (the existing neutral body), Longline, Broad and
Compact. These are choices of silhouette, not categories of people.
Selecting one changes shape only; skin, eyes, outfit, hair, current pose
and camera are retained. Undo restores the exact previous shape in one
step; redo restores the preset. Repeating a selected shape is a no-op.
All sliders remain individually editable. Project and GLB formats are
unchanged; a preset is saved as ordinary shape values, not a preset ID.

![Independent front and side inspection of four original starting shapes](evidence/proportion-presets.png)

The four silhouettes are demonstrably different, but the procedural
character still looks stylized and needs further anatomy and surface
work. This is not a photorealism, physical-device or Blender acceptance
claim.

## Reproduce
```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_presets -- new-preset-evidence
python3 graphics/validation/render_diagnostic.py new-preset-evidence --presets
```

The four initial characters use the same default appearance. The
exporter refuses an existing output directory. Geometry tests check all
12 preset/outfit combinations, finite mesh data, bounded indices, distinct
static GLBs and valid rigged GLBs. Longline is taller than Balanced,
Compact shorter, and Broad wider. The Balanced project and static GLB
are exactly byte-identical to the preceding neutral reference.
All eight independent static/rigged GLBs have zero errors/warnings; 23,883
to 23,889 corresponding vertices match to within 0.09 micrometres.

The core preset application test was written before the new API. Core
coverage is 226/226 production lines and 52/52 branch outcomes. Native
session/panel 122/122 and 329/329 lines with 6/6 and 42/42 branches;
browser bridge 68/68 and 8/8; mobile ABI 98/98 and 26/26. All original
geometry, renderer, storage and preview floors pass.

Actual Chromium editor checks pass at both root and subpath (16/16
each), including clicking Broad, checking preserved appearance/pose,
undoing and redoing the exact project. The isolated native panel
test clicks the preset, saves checked v6 fields and undoes back to
identical legacy project bytes. Swift and Kotlin/JNI host tests return
byte-identical Broad projects and exports, including invalid ID/no-op
handling. Native mobile SDK builds and physical runtime are pending.
No new runtime dependency, geometry code or persisted field is required.

![Actual isolated native panel after applying Broad to a posed, styled character](evidence/native-proportion-preset.png)
See [baseline CPU benchmark](benchmarks.md#proportion-preset-controls).

For silhouette changes that preserve the authored face and expression, use
[independent body starting shapes](body-presets.md).
