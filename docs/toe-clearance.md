# Original toe socket clearance

The remaining strict crossing in each of Broad and Compact is between
the adjacent big and second toe roots. Keep the connected socket loops,
lengths, pad taper, depth, UVs and indices, but reduce the two transverse
half-widths from 11.3/9.0 mm to 10.5/8.3 mm. This is the same anatomical
adjustment on each foot; the three smaller toes are unchanged.

![Original Broad foot before and after](evidence/toe-clearance.png)

Test-first: Broad fails on triangle vertices [9786, 9960, 9959] and
[9730, 10006, 10017]. The corrected surface passes four presets,
eight mass/hip/height corner combinations and two all-morph extremes,
while the fourteen earlier hand checks remain green. Independent
whole-cage strict crossings now report zero in all four presets:
Balanced, Longline, Broad and Compact. The detector deliberately excludes
coplanar, shared-vertex and near-boundary intersections; this is not a
proof of collision-free posing or manufacturability. Both the existing
posed-foot and posed-legs Kotlin fixtures report zero strict foot pairs
before and after.

All 11,576 rest cage vertices and 22,980 triangles are retained with
exact indices and UVs. 220 positions change by at most 0.851 mm, solely
at the toe rings. All four static and rigged preset pairs retain their
materials, rig, topology and non-foot primitives, except the trouser hem
float-level interpolation differences (position < 0.014 micrometres,
unit normal component < 2.1e-6 and weight < 1.8e-7). The affected
72 toenail vertices move at most 0.551 mm and retain their joint bindings.
The existing interpolation tolerance is unchanged. See
`graphics/validation/compare_toe_clearance.py` for independent export
comparison; it permits only bounded toe/cuff changes and exact other
attributes.

All geometry tests and strict Clippy pass; body source coverage is
625/625 lines and 74/74 branch outcomes, all other floors unchanged.
Both browser hosting paths pass all 48 checks, with 44 old projects
byte-identical and all 106 GLBs passing the scoped content comparison.
Swift/Kotlin host smoke and isolated surfaceless GLES pass; 52 projects
and 28 camera records are byte-identical and all 98 GLBs pass the same
comparison. Independent validator reports no errors or warnings in the
12 standalone, 98 mobile and 106 browser GLBs. Both isolated native GUI paths (panel and keyboard) passed, including
reopen, byte-exact repeat export, focus/close recovery and resize. All
44 earlier native project files were byte-identical and 16 native GLBs
passed the scoped comparison and independent validator. Renderer and
desktop tests and strict Clippy passed. No physical GPU, phone or Blender verification is claimed.
