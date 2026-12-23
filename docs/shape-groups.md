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
