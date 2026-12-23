# Desktop recovery copy

F4 saves the working character to a separate recovery file next to
the active project, for example `character.recovery-1.formwright`.
It searches up to 100 suffixes, skipping existing/invalid/locked
copies using the storage layer's atomic create-if-absent operation;
no existing file or cooperating writer's lock is replaced.
A full collision set or I/O failure returns an explicit error.

This is a recovery action, not Save As: the original active filename,
working model, saved baseline, undo history, viewport and dirty
indicator remain unchanged. A recoverable copy is therefore available
even when F5 cannot overwrite a changed external revision. The user
can undo or save the original separately and reopen the recovery copy
using the normal project path. F4 does not perform any automatic
background writes or choose a new active project.

Tests written before implementation prove that a competing external
revision is preserved, valid/invalid and locked destinations are
skipped, the new copy exactly represents the active unsaved edit,
a missing directory fails without mutating the session, invalid
paths are rejected, the original save conflict remains effective,
and an exhausted 100-name set is untouched. All 16 desktop session
tests, panel and desktop Clippy pass. Session source coverage is
208/208 lines and 18/18 branch outcomes; panel 532/532 and 98/98.
No new dependencies or formats.

Targeted isolated software-rendered native verification passed:
F4 created the second numbered recovery file, preserving the first
existing sentinel and the externally changed active file. The
working height of 300 was saved in the recovery copy while the
active disk height remained 200; dirty state and viewport stayed
unchanged. Undo and F12 returned to the exact neutral frame; the
app closed cleanly. No physical GPU claim.

Both complete native panel and keyboard smoke suites passed on the
actual milestone; all 40 previous native project and GLB artifacts
(21 panel and 19 keyboard) remained byte-for-byte identical. The
new recovery copy is independently checked for canonical bytes,
exact state, non-overwrite, and unchanged viewport; full renderer
and desktop tests and strict Clippy passed.
