# Reload a saved desktop project safely

The desktop viewport uses F12 to reload the active project's saved file
without closing the editor. This is useful when another editor or CLI
has updated that file. Unsaved changes are never replaced by reload:
the viewport says to save or undo first, and leaves the working copy,
history, and disk file untouched. A missing or invalid project likewise
leaves the active session untouched and reports an error.

The session prepares a separate replacement using the valid saved
snapshot, retaining the current inspection/camera and resetting the
new editor's history/reference state. The native app uploads that
replacement's geometry before swapping; if the upload fails, the
previous model and viewport remain intact. This adds no dependencies
or project-format changes and is not a file picker or arbitrary
external-file import.

The test was written before implementation and initially failed to
compile because there was no safe preparation operation. It now
verifies dirty refusal, a changed saved revision, exact preserved
original state and redo, a missing and invalid project, retained
camera/inspection/projection, a clean replacement with empty history,
and successful subsequent conflict-safe save. All 14 session tests,
panel tests and desktop Clippy pass. Measured session source coverage
is 196/196 lines and 16/16 branch outcomes; panel coverage remains
532/532 and 98/98. The OS/GPU adapter is tested by native smoke,
not included in that source-coverage claim.

A targeted isolated software-rendered native window verified missing
file refusal, an external saved height of 200 reloaded in place, and
a dirty height of 300 refused without modifying the external file.
Undo followed by a clean reload restored the original neutral frame
pixel-for-pixel. The app closed cleanly (no physical GPU claim).

Both complete native panel and keyboard smoke suites, renderer
tests and strict desktop Clippy passed on the actual milestone.
All 36 earlier native project and GLB artifacts (19 panel,
17 keyboard) remained byte-identical. The first full panel run
completed all interactions; its projection screenshot comparison
also included the newly displayed reload status line. Restricting
that crop to the projection control itself retained the exact
orthographic-label change and perspective-label restoration checks;
all other image and interaction assertions were unchanged.
