# Lid closure and alert expression

The 22nd signed shape control moves the actual upper and lower eyelid
surfaces over the existing eyeballs. At zero the old geometry and project
bytes are unchanged. Positive values lower the upper lid farther than
the lower lid rises, meeting at a slightly lowered sloped seam at 1000.
Negative values lift the upper lid and lower the lower lid for an alert
expression. This is distinct from the existing Eye Opening proportion
control. The eyeballs retain their separate gaze rotations; the skin
aperture and outer eyelid attachment remain unchanged, and the tapered
upper lashes follow the inner rim.

![Alert, neutral, half-closed and closed expression from two angles](evidence/lid-closure.png)

This is a manually editable expression, not a temporal blink animation
or a watertight merged eyelid mesh. The project version FWRIGHTF (V15)
uses 109 bytes for non-neutral lid closure, including the two existing
gaze slots. Resetting closure restores the exact applicable earlier
canonical version, including V14 for a remaining gaze edit. V1–V14
are still readable and their existing bytes are unchanged.

The test-first pupil ray fixture failed before the geometry change.
The closed lids now occlude the pupil vertices across three simultaneous
extreme facial proportion sets. Another fixture verifies that the upper
lid travels farther than the lower lid, the negative alert direction,
and closure over both iris/pupil sets with ±30° yaw and 20° pitch.
The original skin, eyeball positions, and outer lid ring remain exact;
undoing the edit restores the full static GLB bytes.

Both direct Chromium hosting paths passed all 34 tests, including save,
reopen, closed gaze, reset, and unchanged neutral export. All 84 earlier
browser project/GLB files remain byte-identical. Swift and Kotlin host
tests pass and match project, mesh, skeleton and preview bytes.
All 133 earlier mobile project/GLB/camera/preview files remain
byte-identical. The 24,958-vertex blink preview matches the native
renderer packer and GLB, with distinctly changed face pixels and exact
repeated frames in software GLES. No physical mobile device or GPU was
tested.

Independently validated browser/mobile and diagnostic GLBs have zero
errors/warnings. Native/Wasm static geometry matches within 0.120 µm
position and 0.0000022 normal; reconstruction of the 37-joint closed
rigged GLB agrees within 0.087 µm. No additional dependencies.

Coverage remains complete for all existing measured production files:
engine 368/368 lines and 138/138 branches, headless 129/129 and 52/52,
scene 1290/1290 and 124/124, desktop panel 528/528 and 98/98; existing
storage, renderer, browser bridge and mobile floors pass unchanged.

The combined transactional browser-save correction and lid expression
passed 39 Chromium tests on each hosting path (78 total), with all 90
direct-test projects and GLBs exactly reproduced. The complete native
graphical panel regression passed, including stored V15 and pixel-exact
undo to the open eyes. Core, geometry, browser bridge, and mobile
Clippy pass.

The full native keyboard regression, software offscreen renderer, desktop
tests and Clippy passed as well. All 26 previous panel/keyboard GLB and
project artifacts remained byte-identical.

## Release CPU benchmark

Three alternating serial 120-sample release runs on Omarchy ARM64,
using the existing `benchmark_scene --common` fixture. Median of the
three batch medians (milliseconds):

| Fixture | Scene | Static GLB | Rigged GLB |
| --- | ---: | ---: | ---: |
| Neutral before → after | 4.012 → 3.992 | 4.649 → 4.665 | 5.343 → 5.288 |
| Common pose before → after | 5.228 → 5.243 | 5.799 → 5.811 | 5.327 → 5.367 |

The absolute change in these six CPU measurements is at most 1.03%.
The new `--blink` fixtures measure actual alert, half-closed and closed
scenes: scene medians 3.96–3.98 ms, static GLB 4.65–4.68 ms, rigged
GLB 5.26–5.33 ms. These are CPU preparation/export times, not displayed
frame rates. Raw samples and fixture metadata are in the evidence folder.
