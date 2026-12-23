# Distinctive short hairlines

The former default scalp shell had an unusually low, almost straight
forehead edge. Short styles now reveal more forehead and lift the frontal
temples into natural-looking curved corners. Longer swept styles retain a
lower fringe, while the close crop exposes more of the forehead. The same
original scalp atlas, ear clearance, group flow shading and hair-palette
behavior remain. This is sculpted original hair, not simulated strands.

![Previous and refined scalp hairlines](evidence/hair-fringe-refinement.png)

The test-first neutral fixture initially failed at a center rim of
1.699 m; the revised default exceeds 1.711 m and both front temples sit
above the center rim. All five hair tests including topology under
extreme morphs, ear clearance, surface colors and interpolation pass.
Measured hair coverage 121/121 lines and 6/6 branch outcomes; all geometry
coverage checks remain green. Neutral static/rigged exports have 23,883
vertices (190 fewer than the prior variant), independently match to
0.09 micrometres and validate with zero errors or warnings.

Both 14-test Chromium routes, native desktop panel/keyboard and actual
software wgpu, Clippy, Swift and Kotlin host smoke and software GLES passed.
Posed browser and mobile GLB pairs match within 0.15 micrometres and have
zero independent validation warnings/errors. The Kotlin preview packet
(23,885 vertices, 135,432 indices) matches the desktop packer and GLB exactly.
[Benchmark results](benchmarks.md#short-hair-and-temple-contour) record the
actual release-build CPU measurements; no physical mobile frame claim.
