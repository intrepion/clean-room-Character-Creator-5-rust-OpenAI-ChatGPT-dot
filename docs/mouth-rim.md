# Open-mouth lip rim refinement

The first aperture pilot exposed a bare skin band between its
elliptical skin cut and the independently tapered lip ribbons.
The new clipping field uses the same tapered upper and lower
boundaries as the lip geometry, measured in metres. A small
overlap (at most 1.25 mm) closes the edge where the lips meet
the opening; it is zero for a closed or compressed mouth.

![Closed and opened mouth after rim refinement](evidence/mouth-rim.png)

A test-first ray regression measured 3.25 mm lower and 3.00 mm
upper separation at x = -18 mm before the change. At four
symmetric x positions, both gaps are now zero at a 0.25 mm
sampling interval. The existing signed aperture and mixed
face/pose extreme tests still pass. The malformed split-surface
fixture now allows the wider lip overlap but still rejects a
missing lining surface. Scene coverage is 1148/1148 lines,
106/106 branch outcomes; no floor was reduced.

The new open-mouth export has 24,989 vertices and validates
as a static and rigged GLB with zero warnings/errors; skinned
reconstruction agrees to 0.087 µm. The visual diagnostic
shows the improved pigment-to-opening boundary. The mouth
remains a stylized lining without teeth or tongue.

At half opening, the same eight boundary samples measure
0–0.75 mm separation; at maximum all eight measure zero.
All 64 actual browser test executions passed at root and
subpath. Across 78 prior browser project/GLB files, only the
four intentionally revised open-mouth GLBs changed; project
bytes and all unrelated exports stayed identical. Both
serving paths produced identical artifacts. All 29 GLBs in
one full suite validate without warnings/errors; the native
and Wasm open-mouth positions agree to 0.12 µm.

Both Swift and Kotlin host workflows and isolated GLES
rendering passed. Of 125 prior mobile project, GLB, preview
and camera files, only six opened-mouth GLB/preview artifacts
changed. The revised packed preview matches the GLB exactly,
including 24,989 vertices and 138,906 indices. No physical
mobile-device verification is implied.

The full native Wayland panel interaction passed, including
jaw-open editing, saved-project identity and reset, and all
12 earlier panel project/GLB artifacts remained byte-exact.
The full native keyboard workflow also passed, with all
11 prior project/GLB files including the V13 project exact.
Offscreen wgpu orbit/edit/resize, all seven renderer
preparation tests, and native Clippy passed.
