# Original sculpted hair pilot

Four original hair presets add distinct dark crop, brown sweep, auburn sweep
and silver crop silhouettes and linear material palettes. An asymmetric
anatomically located hairline selects scalp triangles from the same cached
neutral atlas used for fitted outfits. Every displaced vertex follows its
corresponding deformed scalp with bounded positive clearance, and the raised
shell's normals are calculated from its actual directional relief. The
geometry deliberately remains a sculpted scalp shell, rather than thousands
of simulated individual strands. Hairline precision, side/back details,
parting, UV material maps and higher-fidelity strand styling remain future
work. The geometry and all color/shape parameters were authored here.

![Four original hair presets as browser-rendered head crops](evidence/original-hair-pilot.png)

The existing canonical Hair field is now exposed in both browser and native
editor (hair button or 4 key), with undo/redo and local save/GLB export. Two
test-first Rust integration tests verify finite valid meshes, differing colors
and shapes, normalized normals and stable scalp attachment under all extreme
morphs. 68/68 measured lines and 4/4 branches in the hair module; existing
geometry modules maintain their full coverage gates. Native panel source:
242/242 lines and 32/32 branches. Browser tests at root and hosted subpath
rendered and switched all four presets, undid/redid the choice and reopened
the same canonical project. Each actual downloaded silver-hair GLB was
independently validated with zero errors or warnings and 35,583 triangles.
This is a stylized first hair layer, not photorealistic hair anatomy or a
Blender/device acceptance claim.
