# Fine native editing

Choose COARSE / F in the panel, or press F, to switch to FINE / F.
Shape adjustments then move one stored unit rather than 100. Pose
panel adjustments move one tenth of a degree rather than 15°. The
number-key pose cycling retains its existing endpoint-reset behavior
and advances by one tenth of a degree in fine mode. Click the same
button or press F again to return to coarse editing.

The joint labels now show one decimal place even in coarse mode, so
imported fractional angles are never hidden by integer truncation.
The precision switch is session-only, not part of the character or
undo stack. Switching it invalidates only the cached panel overlay;
it does not upload a new character mesh, add a draw call, change a
saved project, or require a new dependency.

![Fine mode shows height +101 and head yaw +0.1°](evidence/native-fine.png)

The panel tests cover every shape and pose control at three sizes,
both precisions and exact fractional angle display. All desktop
session production coverage remains 157/157 lines and 10/10 branches;
panel coverage rises to 412/412 lines and 64/64 branches.

Both isolated native panel and keyboard workflows passed, saving
byte-identical fine-mode projects (height 101 and head yaw 0.1°).
Undo restored the coarse fixture, old native projects and exports
remained byte-identical, and the renderer offscreen and Clippy checks
passed. No steady-render benchmark is claimed for this UI-only change.
