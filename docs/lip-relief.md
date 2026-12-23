# Original three-dimensional vermilion relief

The original lip ribbons sat 0.650 mm forward of the local
skin, with a nearly flat profile. They now include tapered
upper and lower rounded relief, following the existing
mouth-width, lip-fullness, smile and signed jaw-opening
controls. Surface normals are recomputed from the deformed
ribbons and blend back to the underlying skin at the outer
edge and corners. The open-mouth aperture and inner overlap
are preserved. No extra vertices or indices, dependencies,
or saved-project fields are needed.

![Sculpted original lips, closed and opened](evidence/lip-relief.png)

The test-first regression measured a flat 0.650 mm ridge
and edge. The new neutral upper and lower ridges measure
1.862 mm and 2.209 mm respectively, with the same 0.650 mm
boundaries. The normals are normalized, and the lip relief
tapers at both corners. The geometry tests also exercise
the signed aperture and prior oral clearance fixtures.
This is a modest improvement to the stylized face, not
finished realistic anatomy.

The exact scratch-tested scene, tests and coverage floor
are byte-identical to this branch. All 30 eye/face
integration tests passed, with 1267/1267 scene lines and
118/118 branch outcomes covered. No floor was reduced.
Independent GLB validation reports zero errors/warnings;
open-mouth static and reconstructed rigged coordinates
agree to 0.087 µm.

Both 32-test browser suites passed at root and subpath.
An independent per-primitive comparison of all 58 prior
GLBs found only Lips position/normal/color changes; all
other primitives, indices, and material definitions are
exact. All 20 saved project artifacts remain identical,
and both hosting paths produce the same 39 artifacts.

Both Swift/Kotlin hosts and isolated GLES passed. Across
54 prior mobile GLBs only the lip primitive changed, and
all 47 project and camera files remain byte-identical.
This is not a physical mobile-device acceptance test.

The full native panel and keyboard interaction workflows
passed. Independent GLB comparison again attributes the
intended changes exclusively to Lips; earlier project files
remain exact. Actual offscreen wgpu orbit/edit/resize, seven
renderer preparation tests, and native Clippy passed.
