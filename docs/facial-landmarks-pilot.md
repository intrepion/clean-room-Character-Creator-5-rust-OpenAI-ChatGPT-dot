# Original facial landmark refinement

Eyebrows are tapered curved surface ribbons following the morphed brow and
derived from the hair palette. A pair of original lip contours follows the
morphed jaw and face surface, with a Cupid's bow and a small division
between the upper and lower lips. The lip color derives from the skin
palette. The bands are sampled and shaded against the actual deformed
surface, not floating decals or external textures.

The lateral ear relief now has a gentler bounded silhouette; the older
ring peaks made its outline jagged in a frontal view. Both the previous
recessed-concha test and the new adjacent-ring silhouette regression pass.

![Original character facial landmarks at three angles and two shapes](evidence/facial-landmarks-pilot.png)

New tests verify morph and palette behavior, finite normals, both brow
sides and recovery from missing surface samples without partial export.
All existing geometry regression checks pass. The measured source-file
counts are 525/525 scene lines, 42/42 branch outcomes, 180/180 head
lines and 4/4 branches, 114/114 hair lines and 6/6 branches.
Both independently exported GLBs validated with zero errors and warnings
(38,244 and 38,248 triangles). These are still stylized original features;
not photorealism, physical lashes, full mouth/teeth anatomy or a rig.
