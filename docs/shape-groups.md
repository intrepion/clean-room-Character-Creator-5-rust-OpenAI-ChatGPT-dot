# Native shape groups

The native shape panel defaults to All, retaining the original 18
controls in their existing order. Click ALL/G or press G to cycle
Body, Face, and All. Tab cycles the visible controls and wraps at the
end. Switching groups keeps the selected control if it is visible,
otherwise selects the first available control. Fine adjustments,
reset, undo and the pose page remain independent.

![Body group](evidence/shape-body.png)
![Face group](evidence/shape-face.png)

The filter is session-only, changes only the batched overlay and
does not mutate snapshots, geometry, history, dependent render
objects or file formats. The row height now adapts to the number of
visible fields so additional shape controls can fit without hitbox
overlap; up to 24 entries are tested geometrically (actual visual
density should be checked as controls are added).

Test-first coverage checks all 18 shape commands at three viewport
sizes, scoped keyboard navigation including hidden selections, and
capacity for 19–24 rows. Desktop session coverage remains 157/157
lines and 10/10 branch outcomes; panel coverage 467/467 and 70/70.
Both actual native panel and keyboard tests verified body/face
selection, Tab wrap, edit/undo and exact save, unchanged viewport
pixels on group switches, and distinct overlay pixels. Existing
native snapshots and GLBs are byte-identical. Offscreen renderer
and Clippy also passed. No geometry or other client code changed.

## Shared shape metadata and client grouping

The engine now explicitly classifies all twenty morphs as one of eight
body controls or twelve face controls. The match is exhaustive, so a
new morph cannot accidentally be omitted from the groups. Native uses
the same metadata while retaining the existing G key/header behavior.
Wasm and C/JNI expose the same bounded read-only region identifier
(0 body, 1 face, -1 invalid index); no new dependencies or save fields.

The browser defaults to All and offers keyboard-accessible All, Body,
Face buttons, with a selected state and hidden filtered rows. A filter
only changes the control list: it does not edit the project, force a
viewport redraw or change undo/redo. Selecting a hidden group later
shows its actual saved values. The Swift source uses grouped menus and
the Android source adds a category selector in the existing field row.
Group membership is cached rather than re-queried on each edit, and
field-only selection avoids requesting a new render. Device UI smoke
requires the actual mobile SDK/device and is not claimed from host tests.

![Face region selected in a 390-pixel browser viewport](evidence/browser-shape-region.png)

Both actual Chromium hosting paths passed 28 tests each, including the
new visible row counts, active group, unchanged frame pixels, exact
undo/project/GLB after filtering, and 390-pixel layout. All 66 previous
browser project/GLB artifacts and 91 prior Swift/Kotlin host files are
byte-identical; all 28 prior software GLES image files match exactly.
Native metadata ABI host tests verify all twenty ids, the invalid id,
and unchanged working project, preview and undo history.

Engine coverage 332/332 lines and 94/94 reported branch outcomes;
desktop panel 482/482 and 78/78, session 165/165 and 12/12;
browser model 89/89 and 8/8; mobile ABI 133/133 and 32/32, preview
56/56 and 24/24. Existing floors pass and increased counts are locked.
The browser WASM size changes from 2,637,762 to 2,638,264 bytes
(+502 raw); deterministic gzip is 927,598 → 927,589 bytes.

Both actual native panel and keyboard workflows passed after adopting the
engine metadata. All 20 prior native project/GLB files and five previous
viewport/panel screenshots per workflow (body, face, reset and filtered
groups) are byte-identical. Native offscreen wgpu, Clippy and formatting
passed.
