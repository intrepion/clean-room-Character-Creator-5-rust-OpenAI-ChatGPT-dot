# Original fitted outfit pilot

Three original, static outfit silhouettes now cover the standing control cage:
studio jersey and trousers, long sleeve and trousers, and sleeveless top
with shorts. Their separate upper/lower material primitives follow the
deformed cage. A cached neutral reference identifies the anatomical region
independent of the current morph values; each selected indexed vertex comes
from the corresponding deformed body vertex with positive normal clearance
(8 mm top, 4 mm bottoms). The underlying skin remains intact; this is an
early close-fitted garment shell, not cloth physics, resolved hem thickness,
wrinkle modeling, a finished garment cut or a realistic human. No source,
art or geometry of another product was used.

![Actual browser frames of the three original fitted outfit silhouettes](evidence/original-outfits-pilot.png)

All three styles can be selected through the HTML Outfit menu or the native
raw-wgpu outfit button / 3 key. They use the existing canonical Outfit field
and undo/redo, local save and GLB export. Tests verify meshes and colors differ,
indices are finite and used, normals unit length, and every clothing point
is anchored to the corresponding deformed skin under simultaneous extreme
morphs. New outfit module coverage: 70/70 measured lines, 12/12 branches;
existing geometry modules retain complete measured coverage. Desktop panel
236/236 lines, 30/30 branches; session unchanged.

Isolated Chromium at root and hosted subpath rendered and switched all three
styles and verified undo/redo and exact project bytes after reload. Actual
browser-exported shorts GLBs independently validated with zero warnings or
errors, 30,240 triangles. The default style covers the body instead of
presenting the earlier unclothed mannequin. Future work: original hair,
detailed fingers/toes, anatomical landmarks, material maps, garment edges and
folds, rigging and Blender inspection. No claims of photorealism or physically
simulated clothing.
