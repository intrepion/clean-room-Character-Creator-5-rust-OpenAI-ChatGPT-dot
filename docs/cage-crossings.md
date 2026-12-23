# Development-only strict crossing diagnostic

`graphics/validation/cage_crossings.py` reads an ordinary original
standing body cage GLB and uses a spatial grid to find triangle
candidates. It excludes shared vertices after micrometre-scale welding
and tests each remaining edge for a strict intersection with the other
triangle's interior, in both directions. It reports triangle-pair
counts, normalized vertical bands, and example triangle identifiers
and coordinates. No runtime dependency or release gate changes; NumPy
is already used by the independent software diagnostics.

This is deliberately a *partial* diagnostic: coplanar overlaps,
boundary-only contacts, shared-vertex crossings and intersections
near edges are excluded. Zero strict crossings is not a proof of
a watertight, manufacturable, collision-free or animation-ready mesh.
A pair is not a unique intersection event.

Four synthetic cases (interior crossing, parallel separation, shared
vertex/coplanar overlap, boundary contact) pass. The current neutral
cage is byte-identical to the previous exported 11,576-vertex,
22,980-triangle fixture. Each of the four original face presets
returns 16 strict crossing pairs, all in the normalized 0.4–0.5
height band near the two hands. The neutral results are identical
for 17.5, 35 and 70 mm grid cells. The original welded edge/manifold
checks are not enough to detect this type of issue. The next step is
to isolate and correct the hand surface overlap, including morphed
and posed variants, without reducing existing coverage or changing
the fixed-index cage topology unnecessarily.

Reproduce from any private work directory containing generated
standing-body GLBs (not the clothed, rigged or shape-target file):

    python3 graphics/validation/cage_crossings.py /path/to/neutral-cage.glb

This reports existing geometry; it does not modify the model or
claim that the issue is fixed.
