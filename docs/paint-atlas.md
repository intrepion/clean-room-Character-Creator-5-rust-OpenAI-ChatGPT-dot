# Experimental original rest-cage paint atlas

The original UVs serve geometry landmarks and procedural vertex tinting.
They are not a texture-paint layout: the neutral body cage had 1,900
zero-area UV triangles and summed triangle area 10.978 in a unit square,
which necessarily implies overlap. Changing those coordinates in the
shared editor would risk changing unrelated appearance controls.

This **optional offline development/export tool** adds a separate paint
UV channel to original unposed body and editable morph cages. It does not
change the runtime mesh, project encoding, existing exports, appearance,
rendering or skin weight algorithm. No new dependency is introduced; the
Python diagnostic tools already use NumPy and Pillow.

![Original neutral paint atlas, chart islands shown in distinct colors](evidence/paint-atlas.png)

It creates deterministic connected planar charts from the same neutral
reference, rejects overlaps during growth, admits faces only when at least
half their reference surface area remains in projection, and packs charts
with a four-pixel minimum outer gutter and an eight-pixel inter-chart
bounding-box gap at 2048 resolution. Seam vertices are duplicated only
where the same source vertex needs coordinates in another chart.

| Neutral reference property | Existing | Opt-in paint cage |
|---|---:|---:|
| Triangles | 22,980 | 22,980 |
| Vertices | 11,576 | 13,809 |
| Paint UV degenerate triangles | 1,900 | 0 |
| Packed UV triangle area | overlaps | 35.54% |
| Strict overlapping UV triangle pairs | not a paint atlas | 0 |
| GLB size | 647,324 bytes | 829,452 bytes |

The result has 109 charts, including 13 single-triangle charts. The
smallest triangle is 2.62 square texels at 2048 resolution. The independent
[float32 export audit](evidence/paint-atlas-audit.json) checked actual
exported UV data, not just the packer's internal coordinates; all 457,674
candidate triangle pairs had zero strict interior overlap. This is an
experimental bake/paint starting point, not an artist-authored unwrap:
seam placement, chart fragmentation, distortion and texture projection
still need artist feedback. The original UVs are available unchanged as
`TEXCOORD_1`; `TEXCOORD_0` is the new atlas in these opt-in files.

## Example

Use one canonical neutral reference for **every** shape to preserve the
paint correspondence. The tool expects the exact original cage index
sequence and semantic UVs and rejects mismatching inputs. It refuses to
overwrite the destination. From the repository root, in a fresh scratch
folder with unique output filenames:

```sh
cargo run --locked -p formwright-headless -- new /path/to/neutral.formwright
cargo run --locked --manifest-path graphics/Cargo.toml --release \
  --example export_body -- /path/to/neutral.formwright /path/to/neutral.glb
cargo run --locked --manifest-path graphics/Cargo.toml --release \
  --example export_cage_morph -- /path/to/edited.formwright JawWidth /path/to/editable.glb
python3 graphics/validation/paint_atlas.py \
  /path/to/neutral.glb /path/to/editable.glb /path/to/paintable.glb \
  --preview /path/to/paint-atlas.png
python3 graphics/validation/audit_paint_atlas.py /path/to/paintable.glb
python3 graphics/validation/compare_paint_cage.py /path/to/editable.glb /path/to/paintable.glb
```

The opt-in grid is not for a posed/clothed character or automatic transfer of
textures from other products. A Blender import/texture-paint workflow would
use the first UV set and retain the second for diagnostic correspondence;
Blender itself was not installed or tested on this host.

## Evidence

All 16 combined original body/face presets and four editable cages (Height,
JawWidth, ThighGirth, ArmLength) share one byte-identical paint UV and
seam-split index map. Each independently validated without errors or
warnings. An independent triangle-corner comparator verifies exact
positions, normals, original UVs, material, all retained morph deltas,
triangle order and target metadata. The independent overlap audit passed
for each file. Repeating the neutral export produces byte-identical GLB.
Synthetic tests exercise boundary contact versus overlap, connected chart
growth, deterministic packing, seam correspondence, retained morph targets,
refusal to overwrite and mismatched topology rejection. No shipping code,
coverage gates, dependency locks or normal editor export changes.

To export the existing original skin pigment as an embedded sRGB PNG
without changing the editor, see the [optional skin bake](skin-bake.md).
