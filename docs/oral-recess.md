# Recess anterior oral surfaces at extreme proportions

The original anterior dental/tongue pilot revealed a
submillimetre protrusion past the former face surface in a
very wide smile. The upper dental row is inset slightly,
and the tongue is narrower and located deeper in the cavity.
The central ray checks still show both sets of teeth and
the tongue between the old skin surface and the interior
lining, with a separation between the front incisors.

![Recessed oral geometry](evidence/oral-recess.png)

The first all-vertex projection fixture failed. With a
conservative depth-only adjustment it still detected a
0.571 mm protrusion at the wide extreme. The additional
tongue-width adjustment removes it. The final test verifies
every vertex of all three parts for neutral, narrow/frowned,
and wide/smiling proportion fixtures at openings 1, 500,
and 1000. It filters only triangles whose projected bounding
boxes cannot contain any ray. All tested vertices retain
over 0.1 mm clearance inside the former skin. This is a
bounded regression, not a claim about every morph
combination or complete oral anatomy.

Exact scratch-tested application and build sources match
this branch. The full geometry suite and Clippy passed,
with scene coverage 1234/1234 lines, 114/114 branch
outcomes. No coverage floor was reduced. The 26,120-vertex
open-mouth model retains the same topology. Static and
rigged GLBs are 1,518,976 and 2,157,528 bytes respectively;
independent validation reports zero errors/warnings and
the skin reconstruction agrees to 0.087 µm.

All 64 browser tests passed at root and subpath on the
same application source, and all 29 root browser GLBs
validate with no warnings/errors. Native/Wasm positions
agree to 0.12 µm. Across 78 prior browser artifacts, only
the four intended open-mouth GLBs changed; all project
bytes and root/subpath matching files remain exact.

Both Swift/Kotlin host workflows and isolated GLES passed.
Of 125 prior mobile artifacts, only six intended open-mouth
GLB/preview files changed. The V13 project is exact and
the packed preview matches all 26,120 vertices and
145,146 indices. Physical-device acceptance is not claimed.

The full isolated Wayland native panel and keyboard workflows
passed. All 24 prior native project/GLB artifacts are byte-exact,
including each V13 jaw project. The actual offscreen wgpu
orbit/edit/resize test, all seven renderer preparation tests,
and native Clippy passed.
