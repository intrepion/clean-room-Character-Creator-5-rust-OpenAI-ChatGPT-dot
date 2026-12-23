# Original coordinated eye gaze

Yaw and pitch rotate both authored eyeballs, including the sclera, iris
and pupil, around their sampled anatomical centers. This is independent
of head yaw, facial shape, and skin color. The iris moves inside the
existing eyelid opening; the eyelids and surrounding skin are not
deformed by gaze. The desktop's fifth pose page (P, then 5 and 6), web
sliders and mobile source controls expose the same signed axes. The
ranges are ±30° yaw and ±20° pitch. Mirroring reverses yaw, not pitch;
reset, undo and redo follow the shared editor history.

![Neutral and turned gaze in three viewing angles](evidence/eye-gaze.png)

A new 107-byte canonical project version, FWRIGHTE (V14), appends two
tenths-of-a-degree joint values. Clearing both gaze axes returns the
exact prior canonical format; V1–V13 continue to read without migration.
The rigged GLB adds two independently rotatable eye joints to the existing
35-joint hierarchy, as children of the head. Only the three eye
materials use the new rigid weights. Static GLB neutral and older
project exports are unchanged.

Independent GLB skin reconstruction for the browser's maximum gaze
fixture matches 24,958 vertices within 0.103 µm. The browser and
independent Swift/Kotlin host projects are byte-identical; native and
Wasm static geometry agrees within 0.120 µm in position and 0.0000022
in normal. Swift and Kotlin produce exactly matching export bytes.

Test-first eye geometry and canonical project fixtures pass. Both
Chromium hosting paths pass all 33 tests, including gaze, save/reopen,
reset and exact neutral export. The new eye rigs are also independently
validated in the existing browser and mobile host CI checks. Prior
browser static GLBs and projects (52 files) and prior mobile projects,
static GLBs, cameras and packets (102 files) remain byte-identical.
No dependencies added. This is a coordinated pose pilot, not anatomical
eye tracking, vergence, blink simulation, or physical-device validation.

An independent importer additionally rotates the two neutral GLB eye
joints without the editor, moving 1,369 vertices of each eye by more than
1 mm while unrelated vertices remain within 0.087 µm of the bind shape.
Resetting the imported rotations recovers the bind geometry within
0.087 µm. The previously verified imported elbow edit also remains
covered by the same independent consumer.

The mobile Swift/Kotlin preview packets match byte-for-byte. Their
24,958 vertices and 138,864 indices are identical to the native desktop
packer and positions/normals match the GLB exactly. Software GLES
renders visibly different face pixels for gaze versus neutral with the
same camera, and still produces exact repeated frames. These checks
exercise the shared mobile renderer pathway on a host, not a phone.

The local combined transactional browser save fix and gaze changes
passed 38 Chromium tests on each hosting path (76 total), with all
prior direct-test project and GLB artifacts byte-identical. Core,
geometry, browser bridge, renderer, desktop session/panel and mobile
coverage retain all measured branch outcomes. The importer also
reconstructs all 54 matching previously tested browser and mobile
static/skinned export pairs.

Both native keyboard and graphical panel full regression scripts passed;
the gaze frame differs from neutral, undo restores exactly the original
face pixels, and 20 prior project/static GLB artifacts are byte-identical.
Renderer offscreen tests, full desktop tests and Clippy pass.

## Release CPU comparison

The existing `benchmark_scene --common` (120 samples per operation)
ran three alternating serial releases on Omarchy ARM64. Median of the
three batch medians, microseconds:

| Fixture | Operation | Before | After |
|---|---|---:|---:|
| Neutral | Scene | 4194 | 4092 |
| Neutral | Static GLB | 4894 | 4952 |
| Neutral | Rigged GLB | 5701 | 5654 |
| Common pose | Scene | 5561 | 5538 |
| Common pose | Static GLB | 6056 | 6105 |
| Common pose | Rigged GLB | 5646 | 5613 |

Changes are between -2.41% and +1.19% in these workloads; these are
CPU preparation/export timings, not frame-rate measurements.
Raw timing and fixture metadata are in the evidence folder.
