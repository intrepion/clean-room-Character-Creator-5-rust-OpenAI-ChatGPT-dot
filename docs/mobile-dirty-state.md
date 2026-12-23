# Canonical mobile edit status

The Swift and Kotlin studio sessions compare the exact canonical working
snapshot with a separately retained saved baseline. This replaces the
previous sticky UI Boolean, which could remain dirty after undoing back
to the saved character. A download/export, camera orbit, reference
comparison, invalid import or failed save does not accept a new baseline.

The iOS app storage accepts a baseline only after a valid saved file
opens or its atomic write succeeds. Android loads and accepts the
app-owned file first, then restores any separate working snapshot and
saved baseline from its instance-state bundle. The baseline is copied
at the Kotlin boundary; caller changes to returned or supplied arrays
cannot change the retained baseline. Android retains file protection
for invalid disk or restored snapshots. Save/open/close prompts use
the exact comparison, and both app source UIs prefix operation messages
with “Unsaved edits” or “No unsaved edits”.

Test-first host builds of both wrappers failed for the missing dirty
comparison API. The independently compiled Swift and Kotlin host
smokes then passed change/undo/redo, save baseline, export without
acceptance, camera/reference, invalid import, Swift successful atomic
save and failed-write preservation, and Kotlin restoration of a
separate working snapshot and saved baseline. All 160 prior mobile
project, GLB, preview and camera artifacts remained byte-identical.
Swift app source syntax parsed; the Android and iOS SDK app builds
and physical on-device UI/rotation tests are not verified here.
No Rust, project schema, geometry or dependency changes.
