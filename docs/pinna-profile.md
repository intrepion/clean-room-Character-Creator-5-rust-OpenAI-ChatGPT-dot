# Compact original pinna profile

The neutral lateral ear relief was visually broad in the frontal
viewport. Reduce the projection while deepening the existing concha
so the helix remains a distinct form. The signed EarProjection
range remains useful for different character shapes; neither a new
morph nor a new save format is needed.

![Previous and revised head, front and side views](evidence/pinna-profile.png)

Test-first neutral half breadth was 93.542 mm and failed the new
85–89.5 mm range. The refined neutral half breadth is 88.937 mm;
the narrow/broad controls yield 84.409/93.465 mm. The first simple
scale failed the established upper-helix relief assertion, so the
concha was deepened until every prior helix, concha, profile,
smoothness and morph test passed unchanged. All geometry targets,
strict Clippy and existing line/branch coverage floors passed.

Independent static and skinned validation reported no errors or
warnings; reconstructed positions agree within 0.087 micrometres.
Neutral changed skin positions max 4.681 mm; unrelated primitives,
skin topology, UVs, joints and inverse binds are exact. The original
scalp shell follows the revised skin; the neutral clipping set adds
one vertex and two triangles (all 14 material draws retained).
Across the actual browser and mobile exports, only skin and
attached scalp geometry/colors change; the scalp clipping change
is zero to two vertices and zero to four triangles. No new
dependency or texture.

Direct Chromium 38 tests at each hosting path passed (76 total);
78 GLBs passed the semantic comparator, 32 project files byte-exact.
Swift/Kotlin host smokes passed, 72 GLBs changed only in allowed
parts, 39 project and 16 camera files exact. All 32 independently
checked preview packets match their actual GLB; GLES software
rendering passed (not a physical Android run).

Three alternating uninstrumented 120-sample release batches showed
neutral scene 4.029→3.988 ms, static GLB 4.968→4.745 ms, rigged GLB
5.656→5.405 ms. All nine median observations were 1.0–4.9% lower in
these runs; this small geometry edit is not claimed to cause a
speedup. Benchmark executable grew 32 bytes. The measured data
are CPU preparation/export latency, not displayed FPS.

The neutral mobile packet matches the production desktop packer
exactly (24,959 vertices, 138,870 indices). The V17 browser/mobile
project is byte-identical; independent cross-platform static and
rigged validation retained sub-micrometre agreement.

The combined transactional browser build passed 43 tests at root
and 43 at the project subpath. All 110 direct browser project
and GLB artifacts were byte-identical to the combined build.

Both complete isolated native panel and keyboard suites, all nine
renderer tests, desktop tests and strict Clippy passed. All 32
prior project snapshots remained byte-identical; all twelve earlier
native GLB exports retained every part except the allowed pinna
skin and attached scalp changes.
