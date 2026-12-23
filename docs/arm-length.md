# Independent arm length

Arm length adjusts the original upper/lower arm centerline from the
shoulder to the wrist by up to ±16%. The wrist and connected hand
translate together instead of scaling the palm and fingers. Shoulder,
elbow and wrist bind pivots use the same deformation; procedural wrist
and elbow weight transition heights track the changed reach. Existing
leg/head geometry and index/UV topology stay the same, while fitted
garments follow the existing shape atlas. This remains an original
stylized human anatomy pilot, not a photorealistic body.

![Shorter, neutral and longer arms from front and side](evidence/arm-length.png)

The new field uses the existing bounded signed integer morph command
and undo/redo. V10 uses eight-byte marker FWRIGHTA and a canonical
97-byte snapshot only when arm length is nonzero. Resetting it emits
the exact previous appropriate v1–v9 format. Replay v10 adds the
arm-length command; older versions reject it. No new dependency.

Test-first core coverage: engine 320/320 lines, 86/86 branch
outcomes, CLI 109/109 and 42/42, storage 76/76 and 12/12.
All geometry floors pass; body 515/515 and 52/52, pose 284/284
and 46/46; all 19 fields remain bounded and topology is preserved.
Tests cover visible bilateral reach, unchanged head/legs, and
one-sided elbow/wrist movement of the original nail plates while
the opposite arm remains exact. Core/geometry Clippy, formatting,
and exact legacy replay checks pass.

All 50 actual browser checks on both hosting paths pass (including
v10 export/reload/import/reset/undo). All 54 prior browser project
and GLB artifacts remain byte-identical. All 46 browser GLBs
independently validate without errors/warnings. The two real
Swift/Kotlin hosts produce matching v10 project, static/rigged GLB
and preview bytes; all 62 previous mobile artifacts remain exact.
Software GLES verifies the new fixture, four mobile GLBs validate,
and the native/Wasm positions match within 0.12 µm with independent
skin reconstruction within 0.1 µm. Actual mobile SDK/physical device
testing is still outstanding.

A separate full-extension pose with left arm raise, elbow bend, wrist
flex and finger curl independently reconstructs the skinned vertices
within 0.18 µm. Five short/neutral/long and posed diagnostic GLBs
also independently validate without warnings/errors.

The real native software-rendered Wayland panel and keyboard workflows
also pass: Body group contains seven fields, Arm Length saves V10 and
undo restores the old bytes. All 20 prior native project/GLB artifacts
remain exact; the V10 mobile preview matches the raw wgpu desktop
upload (24,666 vertices, 137,232 indices). Renderer offscreen tests
and desktop Clippy pass. Desktop panel coverage is 468/468 lines and
70/70 reported branch outcomes.

Three alternating, uninstrumented Omarchy ARM64 release benchmark
batches (120 samples per operation) preserve all prior workload
fingerprints. Median of batch medians for the common scene is
5.359 → 5.358 ms; neutral 4.045 → 4.037 ms and hands
5.408 → 5.373 ms. These are CPU geometry results, not GPU timing
or evidence of a physical-device speedup.
