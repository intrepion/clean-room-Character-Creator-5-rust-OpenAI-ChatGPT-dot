# Refined hairline pilot

The original scalloped grid-cut scalp mesh is clipped directly against the
continuous neutral hairline instead. Every crossing edge has one interpolated
vertex shared by adjacent triangles. Deformed positions, UVs and normals
are interpolated with that same fixed neutral parameter; the relief still
moves with the body morphs. The side contour smoothly rises around the
ear rim and blends into the temple and nape. No extra runtime dependencies.

![A continuous cut scalp contour around the ear](evidence/refined-hairline-pilot.png)

The new regression requires interpolated UV coordinates, no unreferenced
vertices or degenerate triangles and an uncovered upper ear for all four
presets. Previous extreme morph and normalized-normal tests pass. Hair
module coverage reaches 109/109 lines and 6/6 reported branch outcomes.
Neutral and variant GLBs validated with zero errors or warnings, each
37,462 triangles. The picture is a CPU diagnostic of actual exported
geometry. Further hair style, texture, shading and strand detailing remain.
