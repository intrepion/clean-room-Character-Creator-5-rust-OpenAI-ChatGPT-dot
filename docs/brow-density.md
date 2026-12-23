# Denser original tapered brow ribbons

The original two staggered rows of individually attached eyebrow
ribbons read as a thin dotted line at ordinary studio zoom. This
refinement increases root half-width from 0.26 to 0.42 mm at the
widest point, while the existing middle taper and zero-width tips
remain. Clearance is 0.45 mm instead of 0.35 mm to reduce the risk
of the face obscuring the ribbons. The number of strands, triangles,
materials, vertices, draw calls, UVs and index topology is unchanged.

![Independent software GLB view before (top) and after (bottom)](evidence/brow-density.png)

In the same front-view brow crop, pixels darker than RGB mean 60
increase from 198 to 264 (+33%). The existing eye/skin appearance
and outlines are unchanged. This is a denser low-detail representation
of brow hair, not a claim that individual eyebrow hairs are accurately
modeled.

The new projected root width regression fails on the previous 0.398 mm
root and passes with the new 0.62–0.85 mm authored ribbon width,
while the existing tapered-width, placement, skin clearance and
recolor tests continue to pass. The independent neutral GLB comparison
shows only eyebrow POSITION/NORMAL arrays differ, at most 0.229 mm
in 3D position. The neutral validator reports no errors or warnings.
No new dependencies or storage fields.

All geometry tests and strict Clippy passed. The scene source retains
1,551/1,551 covered lines and 148/148 branch outcomes; all other
geometry floors are unchanged. Both Swift and Kotlin host smoke
tests and the software GLES suite passed. Compared with the previous
mobile host run, 52 project files, 28 camera packets and four fixed
cages are byte-exact; the remaining 94 GLBs differ only in brow
positions/normals, maximum movement 0.252 mm. All 98 native GLBs
validate without errors or warnings; all paired preview packets
match the exported GLB packing.

![Software GLES face view](evidence/mobile-brow-density.png)

Both direct browser paths passed all 48 checks each and the integrated
browser build passed all 53 checks each. All 150 direct and integrated
project/export outputs agree exactly. Compared with the prior direct
build, 44 project files and four fixed cages are byte-exact; 102
ordinary GLBs change only eyebrow geometry, and all 106 GLBs validate.
The three face-starting-shape projects remain identical across browser
and mobile hosts; the original cross-platform static comparator passes.
Both isolated native GUI workflows, renderer and desktop tests and
strict desktop Clippy passed. The 48 earlier native project and cage
artifacts remained byte-exact; the twelve regular GLBs change only
eyebrow positions and normals. All sixteen validate without errors
or warnings.
