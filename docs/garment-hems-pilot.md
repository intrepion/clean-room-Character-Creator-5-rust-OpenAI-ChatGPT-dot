# Curved sleeve, waist and trouser hems

All fitted garment boundaries are now clipped against the original
reference anatomy rather than selecting entire triangles at the waist,
elbows or knee/ankle hems. The shirt-to-sleeve lower boundary blends
smoothly across the shoulder width.

The first implementation exposed a real skinning error: a clipped elbow
vertex could drift 4.22 mm tangentially from the corresponding posed body
edge. The corrected mesh splits the incident skin triangles at every
garment crossing, using identical interpolated normals and bind
positions. The original control cage remains intact for shape and
outfit selection. The static and skinned exports therefore use the same
weights at the coincident anchors. This is a fitted shell, not cloth
simulation or collision handling.

![Earlier collar-only clipping versus full garment-edge clipping](evidence/garment-hems-pilot.png)

Tests require both garments to have positive, bit-exact normal-offset
skin anchors, including independently located interpolated original cage
edges; no open or misoriented skin edge below the eye apertures; and
positive clearance without tangential detachment during combined elbow,
arm, hip and knee bends across the three original outfits. No prior
exact anchor criterion is relaxed. All vertices and indexed triangle
topology remain finite and independently validated in GLB.
