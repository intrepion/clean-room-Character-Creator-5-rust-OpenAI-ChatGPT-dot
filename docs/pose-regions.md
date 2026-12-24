# Pose control regions

The browser Pose panel retains All (25 controls) and adds Head & torso
(5), Arms & hands (12), and Legs & feet (8). The shared Rust engine
classifies each joint exhaustively, with a bounded read-only region ID
through the existing Wasm model. No joint ID or persisted field changes.
Filtering hides only control rows; the whole-pose preset, mirror, reset
and undo tools continue to operate on the whole character. A hidden
joint retains its authored value, and switching regions does not create
an edit, alter camera/viewport, request a scene rebuild or change history.

![Actual browser leg-region controls at 390-pixel viewport width](evidence/browser-pose-region.png)

The initial engine and actual browser regressions failed before the
implementation, then passed. All 77 core workspace tests, 15 browser
model tests, and 183 full browser checks (61 in each hosting path) pass.
The 67 prior GLBs and 28 prior project snapshots per path are byte-exact.
All 201 exported GLBs independently validate without errors or warnings.
The new browser test checks visible counts, keyboard edits, hidden value
retention, undo, exact saved bytes, unchanged viewport pixels and the
390-pixel layout. Core engine coverage 538/538 lines, 202/202 branches;
Wasm model 134/134 lines and 8/8 branches. No new dependency, format or
geometry change. Native desktop pose pages and mobile menus remain
unchanged; further native grouping is separate work.

## Native mobile field selection

Swift's editing-field menu now separates the pose fields into the same
three regions. Android retains its existing All and whole-Pose options
and adds the three region choices to Editing category. Selection remains
on its current joint when that joint is visible; otherwise the first
visible field is selected. This changes only selection, not the character.
The C/JNI/Swift adapters reuse the same bounded read-only Rust region
metadata. No new project bytes, dependencies, or ABI-breaking changes.

The native ABI test was written before the new entry point. All 20 mobile
Rust tests, strict Clippy and the Swift and Kotlin host tests passed.
Both host sessions verify the exact 5/12/8 joint membership, invalid IDs,
unchanged project, preview/revision and undo history. All 134 preceding
GLBs, 71 projects, 32 cameras and 53 preview packets are byte-identical;
all GLBs independently validate and software GLES smoke passed. Mobile
ABI coverage 198/198 lines and 54/54 branch outcomes, preview 57/57 and
30/30. Swift app source parsing passed. Hosted iOS/Android SDK builds and
physical-device menu interactions remain separate, not claimed here.

## Native desktop page navigation

The original seven pose pages and all existing field shortcuts are
retained. The small Back control moves to the preceding page; clicking
the page label or pressing P still advances. `[` and `]` navigate
backward and forward directly, including wrap-around from the first
page to presets and back. No pose, shape, camera or history change.

![Actual isolated native panel before and after clicking Back](evidence/desktop-pose-back.png)

The test-first new hit target and wrap regression passes, and the
panel's measured source coverage is 652/652 lines and 112/112 branch
outcomes; session coverage remains 262/262 and 20/20. Both input modes'
actual back/forward screenshot roundtrip matches the original viewport
exactly, with only the intermediate overlay changing.
Both full native walkthroughs passed with the previous 20 GLBs per mode
and 29/28 saved project artifacts byte-identical. All 40 GLBs validated
with zero errors or warnings. No changes to the renderer, shape or pose
model, exports or saved format; physical GPU acceptance is separate.

## Independent head pitch

The Head & torso region now contains six controls and All contains 26.
Arms & hands (12) and Legs & feet (8) are unchanged. The desktop's existing
hip/head page includes the new pitch field; Swift and Kotlin use the same
appended joint ID. See [head pitch](head-pitch.md).

## Three-axis head orientation

Head roll completes the three independent head rotation axes. The Head &
torso region now contains seven controls and All contains 27. Arm and leg
membership is unchanged. The desktop hip/head page includes the new
fourth field; Swift and Kotlin use the same appended joint ID. See
[head roll](head-roll.md).
