# Reset individual editing fields

The native studio's RESET FIELD button and Home key reset just the
selected shape control. Existing adjustments and all other
appearance/pose values stay unchanged. The browser's numeric value
buttons reset the individual shape or pose field (with explicit
accessible names). Mobile's Zero button resets the selected shape,
appearance or pose field to the original default.

All controls use the existing bounded shared editor operations. A
nonzero reset is one undoable edit, while resetting an already-zero
field leaves the redo stack and reference preview untouched. Native
session and layout tests reject missing functionality, then verify
the exact prior snapshot, independent appearance and shape, undo/redo
and resize-consistent hit testing. Desktop production session coverage
157/157 lines, 10/10 branches; panel coverage 386/386 and 56/56.
No new file format, geometry, library, ABI or simulation behavior.

The two independently compiled Swift/Kotlin hosts test resetting the
new lip control and undoing it without losing the prior state. Their
53 previous saved/GLB/preview files remain byte-identical, and
software GLES passed. Both mobile app source controls use the
existing shared setter. Native SDK/device checks remain outstanding.

![Native studio with the separate RESET FIELD control above shape values](evidence/reset-field-native.png)

Both real browser hosting paths pass all 46 tests, including selective
shape/pose reset, exact undo/redo and no-op preservation. All 48 old
browser project/export artifacts remain byte-identical. All 38 browser
and four mobile GLBs independently validate with zero errors or warnings.
The single existing native panel overlay continues to batch all controls
in one draw; no character geometry or exporter code changed.
