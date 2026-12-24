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
