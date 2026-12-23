# Individual foot inspection

The desktop and browser editors can frame either foot independently.
The desktop header has L FT and R FT (or U/I); the browser buttons say
Left foot and Right foot. Existing orbit/zoom and full-body reset still
work. The selected camera target follows height, hip width, leg length,
and the ankle/knee/hip pose chain, including the displayed reference.
The view is session-only, so it does not change project bytes, exports,
undo history, mesh buffers, or project dirtiness.

The shared geometry target is based on the authored foot atlas and
transformed by the selected ankle's rigid skinning chain. Neutral
targets are mirrored; a one-sided pose leaves the other unchanged.
Independent tests confirm that the actual posed nail plates remain near
their selected target. No project field, meshes, renderer buffer size,
or dependency changed. The Swift and Kotlin adapters use the same shared target.

Tests cover target attachment, camera invalidation, panel hit testing,
selection highlighting, pose, reference, and reset. Coverage: geometry
pose 311/311 lines, 50/50 branch outcomes; desktop session 168/168 and
14/14, panel 491/491 and 84/84.

![Actual browser left, right and one-sided posed foot views](evidence/foot-views.png)

Both actual Chromium hosting paths passed all 58 tests, including
pose tracking, independent left/right controls, reset/undo and unchanged
exports. All 66 prior project/GLB artifacts are byte-identical. The
50 prior GLBs retain their independent validation results. The generated
Wasm changes from 2,641,183 to 2,641,328 bytes (+145); gzip from
929,063 to 929,391 bytes (+328).

Both actual native window workflows (panel and keyboard) pass, with
20 previous project/GLB artifacts and six previous scene frames in
each mode byte-identical. The isolated wgpu offscreen check and
Clippy pass; renderer library coverage 119/119 lines and 32/32 branch
outcomes, GPU 184/184 and 12/12. The independent foot view renders
visible shaded foot pixels in both modes without rebuilding geometry.

Three serial uninstrumented release runs, each with five batches of
100,000 target evaluations on Linux ARM64, give a median 77 ns neutral
and 155 ns posed. This is CPU camera calculation, not GPU frame time.

## Mobile bridge

Swift and Kotlin now expose independent left/right foot framing using
the existing three-float C ABI camera-target layout and 48-byte
uniform packet. Invalid sides and null handles return NaNs. Their
platform UI sources add accessible compact buttons in the existing
camera row; physical device layout and native SDK launches are not
yet verified.

Swift native and Kotlin JVM hosts passed the camera/pose/reference
and undo tests. All six new camera packets exactly match raw-wgpu's
desktop calculation. The two hosts generate identical project,
preview and GLBs for the posed foot fixture. The actual GLES software
harness renders distinct left/right and posed foot frames (4,391,
4,391, and 6,731 center skin pixels), and resets exactly using the
same vertex buffers. All 92 previous mobile artifacts and 28 GLES
images remain byte-identical. The new four GLBs independently validate
with no errors or warnings; preview agrees exactly with desktop
24,846 vertices / 138,192 indices and skin position error is below
0.109 micrometers. Mobile ABI coverage 140/140 lines and 32/32 branch
outcomes, preview 56/56 and 24/24. No project or geometry changes.

![Actual software GLES left, right and posed foot views](evidence/mobile-foot-views.png)
