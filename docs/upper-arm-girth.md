# Independent upper-arm girth

A signed body control adjusts muscle-ring circumference independently of
height, arm length, shoulder width and body mass. The two proximal
rings are scaled about their actual relaxed centers after shoulder
junction smoothing; the shoulder socket, elbow, forearm and hand remain
exact. Existing skin topology and UVs are retained. Fitted sleeves
follow the same deformed skin; all three outfits are tested with
asymmetric arm poses and simultaneous height, mass and length edits.

The test-first proximal depth was unchanged before the implementation.
At the middle upper arm the neutral sagittal diameter is approximately
85.8 mm; narrow/broad variants are 66.6/105.0 mm. The upper ring
changes about 15%, tapering to the unchanged shoulder and elbow.
The connected-body validator confirms finite closed oriented topology,
and every vertex outside the two selected ring rows is exact at neutral
other controls. Resetting the control restores exact prior GLB bytes.

![Three upper-arm proportions](evidence/arm-girth.png)

The 24th signed body field is appended, preserving all prior indexes
and canonical project bytes. A nonzero arm girth uses version 17
(FWRIGHTH, 113 bytes); clearing it restores the previous encoded
version, including when neck width remains set. Invalid extension,
wrong magic, out-of-bounds input and replay before V17 are rejected.
The CLI, browser, native desktop, Swift and Kotlin controls use
the same shared field.

Core and geometry tests/Clippy pass. Coverage: engine 382/382
production lines and 154/154 branch outcomes; CLI 137/137 and 56/56;
body geometry 610/610 and 68/68; existing other geometry, storage,
browser, mobile bridge and desktop panel/session floors pass.
The neutral/narrow/broad and rigged diagnostic GLBs independently
validate without errors/warnings. Reconstructed static/rigged
positions agree within 0.087 micrometres.

Browser 37 tests each at root/subpath pass (74 total); all 102
previous project/GLB files are byte-identical. Swift and Kotlin
native host regression passes; all 152 previous mobile project,
GLB, camera and preview artifacts are exact. New V17 browser and
native project files match byte for byte; geometry agrees within
0.060 micrometres, independent reconstruction within 0.087.
Four cross-platform GLBs independently validate without warnings
or errors. Desktop packing matches the shared mobile preview
(24,958 vertices, 138,864 indices). Software GLES checks passed.
No new dependencies, physical-device or Blender acceptance claims.

The combined transactional browser-save version passes all 84
tests (42 each at root and subpath). All 108 direct project/GLB
artifacts are byte-identical. The first combined run reused the
older synchronous-save test harness; restoring the already
required explicit "Saved locally" waits resolved the test failures
without changing the product or reducing assertions.

Three serial alternating uninstrumented release batches of 120
samples each: neutral scene 3.981 → 3.994 ms, static GLB 4.762 →
4.720 ms, rigged GLB 5.387 → 5.399 ms. All nine neutral/common/
posed-hand median changes were within 0.89%. Narrow/broad arm
scene preparation was 3.992/3.975 ms, static GLB 4.709/4.704 ms,
and rigged export 5.380/5.342 ms. Benchmark executable shrank
16 bytes; ordinary GLB sizes are unchanged. CPU preparation and
export timing only, not displayed FPS.

Both complete isolated native panel and keyboard smoke runs passed,
including the new signed upper-arm control, save/reopen, exact export
bytes, resize and dirty-close handling. All 34 prior native project
and GLB artifacts (18 panel, 16 keyboard) remained byte-identical.
The existing grouped keyboard-navigation assertion now checks the
additional UpperArmGirth stop before returning to Height. Full
renderer, desktop tests and strict Clippy passed.
