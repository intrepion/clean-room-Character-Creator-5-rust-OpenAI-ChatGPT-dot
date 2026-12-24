# Editable facial expression starting points

Four original presets change only the three existing expression
controls as one undoable edit: smile/frown, jaw opening,
and eyelid closure. They do not edit structural face/body shape,
appearance, gaze or joint pose. They add no new state fields, file
format, geometry algorithm or runtime dependency. They are static
starting points for editing, not an animation or simulated speech.

| Preset | Smile | Jaw opening | Lid closure |
| --- | ---: | ---: | ---: |
| Neutral expression | 0 | 0 | 0 |
| Gentle smile | 450 | 0 | 0 |
| Open mouth | 100 | 350 | 0 |
| Blink | 0 | 0 | 1000 |

The browser exposes an Expression fieldset; mobile app sources
expose an Expr… menu. On desktop the last pose page (P) contains the
expression buttons beneath the body pose presets. F3 cycles these
four expressions; a custom expression returns to neutral first.
Reapplying an existing expression is a no-op and retains redo.
Every single control remains individually editable.

![Actual browser viewport rendering of three original expressions](evidence/expression-presets.png)

The test-first shared model checks exact encoding and preservation of
an edited identity/pose, atomic undo/redo and neutral reset. Browser,
native host and desktop adapters match those same semantics; invalid
mobile preset indices and null handles are rejected. The mobile
interface is additive with no preview packet layout change.

The actual browser produced each of the three original non-neutral
expressions with a non-neutral height, arm raise and rounded bob;
the project bytes match Swift and Kotlin. All three cross-client
static geometry comparisons match topology, colors and UVs, with
max position difference 0.040 μm and normal difference 0.00000269.
All three independent browser rig reconstructions match (max
position difference 0.203 μm, normal difference 0.000000119).
Each of six native host preview packets matched the optimized
production desktop packer exactly.

All 177 browser tests across three hosting paths passed, including
actual atomic edit, undo/redo and save/reopen. All 195 resulting GLBs
and 130 mobile host GLBs independently validated without errors or
warnings. The 177 previous browser GLBs and 72 ordinary project files
match byte-for-byte. Mobile previous outputs also remain exact;
software GLES passed. The new measured engine coverage is 523/523
lines and 200/200 reported branch outcomes, browser model 123/123
and 8/8, mobile ABI 185/185 and 50/50, desktop session 261/261
and 20/20, desktop panel 634/634 and 110/110. Physical-device
mobile and Blender import verification are not claimed.

Both actual isolated native desktop walkthroughs (panel and
keyboard) passed, including visual change, exact undo/redo, reset,
save/reopen and clean exit. F3 traverses Gentle Smile before Open
Mouth; both changes are separately undoable and redoable. The 36
native GLBs independently validated without errors or warnings;
all previous 32 GLBs and 52 project files are byte-identical.
The new Open Mouth project, static GLB and rigged GLB match
byte-for-byte between panel and keyboard. Independent skin
reconstruction matched 25,121 vertices (max position error
0.087 μm, normal difference 0.000000121).
