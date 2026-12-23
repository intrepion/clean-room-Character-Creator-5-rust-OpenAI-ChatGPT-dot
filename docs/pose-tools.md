# Atomic pose mirror and reset

Mirror Pose reflects the joint controls across the character's sagittal
plane: the eight left/right anatomical pairs swap values, head and
spine yaw reverse sign, and spine bend stays unchanged. Reset Pose
sets all nineteen joint values to zero. Both operations leave body
shape, appearance and session reference intact, undo or redo in one
step, and return from the reference view only if a real edit succeeds.
Neither changes the save format or adds any dependency. A symmetrical
pose or already-neutral pose is a no-op and preserves redo.

![Mirror in the native editor: the raised left arm is now on the right](evidence/mirror-pose-native.png)

![Reset in the native editor: the original proportions and appearance are retained](evidence/reset-pose-native.png)

Native controls sit beside the pose page selector, with M to mirror
and N to reset. Browser and native mobile sources expose the same
controls. The engine owns the transformation; clients do not maintain
separate pose rules. This is reflection of articulation controls,
not an assertion that intentionally asymmetric hair and geometry
become literal mirrored copies.

The test-first core regression verifies all joint pairs, signed yaw,
unchanged spine bend and appearance, canonical pose reset, reference
behavior, involution and exact undo/redo. The actual geometry regression
verifies that more than 100 vertices in each of the corresponding
arm and lower-leg regions move on the newly mirrored side while the
opposite side stays unchanged; reset returns identical neutral export.

Core coverage is 283/283 lines and 58/58 branch outcomes; desktop
session 137/137 and 6/6, panel 348/348 and 50/50, browser bridge
83/83 and 8/8, mobile ABI 115/115 and 30/30. All prior geometry,
storage, preview and renderer floors and replay fingerprints remain
unchanged. Both tested browser routes pass all 18 checks, including
the actual mirror/reset buttons, preservation of shape and exact undo.
The real Swift and Kotlin host adapters return identical mirrored
project and static GLB; independent static/skinned validation of
23,885 corresponding vertices matches within 0.19 micrometres and
reports zero warnings/errors. Prior static project/GLB/preview
fixture bytes remain unchanged, and software GLES rendering passes.
Native mobile SDK/device verification remains pending.

Actual isolated native panel and keyboard mirror/reset tests pass.
They verify mirrored joint bytes, canonical neutral reset, exact undo
to the original posed file and equal restored viewport pixels, with
offscreen wgpu and Clippy passing. The shared desktop packer matches
the native mobile preview packet exactly. See [baseline CPU benchmarks](benchmarks.md#pose-mirror-and-reset-controls).
