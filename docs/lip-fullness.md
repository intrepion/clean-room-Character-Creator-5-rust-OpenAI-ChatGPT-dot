# Independent original lip fullness

The signed lip-fullness control adjusts the upper/lower lip ribbon height
and the corresponding underlying original continuous facial relief,
without changing the mouth width or expression division. Neutral keeps
all previous sculpted geometry byte-for-byte. Wider and fuller lips are
separate controls. The authoring range is intentionally bounded,
and this remains a stylized closed-mouth sculpt.

![Slim, neutral and full lip morph from front and oblique views](evidence/lip-fullness.png)

The original geometry test failed before the morph affected the face.
The new tests check both signed ends, upper and lower extent, exact
mouth-width independence, unchanged brows/division and exact neutral
GLB on reset. All geometry tests pass, scene 902/902 production lines
82/82 branches; bust 226/226 lines 16/16 branches. Engine 312/312
lines 78/78 branches, CLI 105/105 lines 40/40 branches, storage
76/76 and 12/12. Three neutral/slim/full independent GLBs validated
with zero errors or warnings.

A nonzero value uses the canonical 95-byte [v9](format.md#v9-lip-fullness)
project. Prior seven saved project fixtures independently regenerate all
14 static/rigged GLBs byte-identically; clearing the control restores exact
older format bytes. The tests check checksum-repaired invalid and zero
extensions, undo/redo, and CLI v9 replay version gating.

The new v9 browser save/reopen regression initially failed because the
persisted base64 size allowlist lacked 128 characters. That bound is now
included; all 44 actual browser checks pass (22 per hosting route),
including visible edit, undo, persistence and import of the exact older
project. All 42 previous browser project/export artifacts and all
45 previous mobile project/GLB/preview artifacts remain byte-identical.
Swift and Kotlin JNI hosts agree on the new v9 project, preview and
static/rigged exports. Actual software GLES shows changed pixels and
exact repeated views. Independent validation of 38 browser and four
mobile GLBs returns zero errors or warnings; native/Wasm position error
is <=0.12 micrometres and independent static/skinned reconstruction
<=0.132 micrometres. These are host tests, not mobile SDK/device checks.

Web bridge coverage 83/83 lines and 8/8 branch outcomes, mobile ABI
120/120 and 32/32, mobile pack 56/56 and 24/24, desktop session 153/153
and 10/10, panel 384/384 and 56/56; all floors pass. Native SDK source
parses on the Swift host. No SDK was installed.

Both actual isolated native viewport workflows and offscreen wgpu passed.
The panel exercises the eighteenth control and validates exact v9 save
bytes and exact older-format undo; prior controls remain functional.
The new desktop/mobile preview matches byte-for-byte (24,546 vertices,
136,632 indices).

Three alternating uninstrumented release CPU batches on Omarchy using
unchanged neutral/common fixtures: neutral scene 3.914 → 3.906 ms
(-0.2%); common scene 5.223 → 5.204 ms (-0.4%). No measurable added
CPU cost in these fixtures. The benchmark does not measure the separate
nonzero editing workload or physical rendering.
[Raw results](evidence/lip-fullness-benchmark/).
