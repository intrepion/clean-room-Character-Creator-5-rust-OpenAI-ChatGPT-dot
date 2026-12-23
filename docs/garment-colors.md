# Independent garment colors

Choose a shirt and trouser color independently of the three original
outfit shapes. Each has a style-default option and six curated muted
colors: charcoal, ivory, moss, rust, cobalt and sand. Desktop has
TOP/PANTS buttons and T/L shortcuts; the browser has two labeled
selects. Swift/Kotlin host sessions and mobile client sources expose
the same appearance IDs.

![Original rust shirt and ivory trousers in the native editor](evidence/garment-colors.png)

The palette changes only each garment's base material. Original
geometry, UVs, skinning, hem and side-seam vertex color multipliers
remain unchanged. No dependencies, textures, or extra draw calls.
Project v12 adds two appearance bytes to the full v11 layout.
Zero overrides retain the minimal canonical v1–v11 encoding; undo
and export remain deterministic. See [format](format.md).

Core tests cover independent overrides, invalid values and version
magic, historical project bytes, undo/redo, CLI and replay versioning.
Geometry tests exercise all outfit styles and both garment palettes.
Core production coverage is 340/340 lines, 104/104 branch outcomes;
headless 117/117 lines and 46/46 branches; outfit 233/233 lines and
26/26 branches. Desktop panel is 524/524 lines and 96/96 branches.
Existing coverage gates are preserved and strengthened.

Both browser hosting paths passed all 31 tests each (62 total).
Swift and Kotlin host projects, static GLBs, rigged GLBs and preview
packets agree byte-for-byte, including the new V12 fixture. Browser
V12 project bytes agree exactly with both hosts and the native
desktop panel save. Native/Wasm maximum position error is 0.12 µm;
static/rigged skin reconstruction maximum position error is 0.087 µm.
The independent validator found zero errors and warnings on 27
browser GLBs and both new mobile host GLBs. The original 66 browser
exports, 109 mobile artifacts and 43 previously rendered GLES
frames remain byte-exact. The new GLES color fixture renders visibly
different pixels; these are software-rendered host tests, not
physical mobile-device acceptance.

The default and override neutral GLB sizes are 1,454,076 and
1,454,072 bytes; rigged sizes 2,063,840 and 2,063,836 bytes. The
binary buffers are identical, and only material indices 8/9 differ
in the JSON. There is no per-frame geometry or GPU-buffer increase.

The full editor smoke found that a long unsaved-close warning could
exceed the existing 160,000-float overlay budget after adding the
two controls. A test reproduced 161,760 floats. Coalescing identical
adjacent bitmap glyph rows into one rectangle preserves the exact
covered area and color without raising the buffer budget. The new
dirty reference-view test checks long status strings on every pose
page and passes within the existing bound.

The subsequent full actual software-rendered native panel and
keyboard workflows, including the Escape unsaved-close warning,
passed along with the offscreen renderer and Clippy. Twenty
previous native project/export artifacts are byte-identical. Ten
previous actual panel images per input mode are pixel-identical
outside the intentionally changed appearance row, confirming glyph
coalescing does not alter the existing text rasterization. Both
new color editing routes save the same V12 project as web, Swift
and Kotlin.

Three alternating uninstrumented release CPU batches on Linux ARM64
measured neutral scene 4.073 → 4.117 ms (+1.09%), common scene
5.410 → 5.420 ms (+0.18%), and hands scene 5.428 → 5.430 ms
(+0.05%). The default fixture fingerprints, counts and export sizes
are exact. Within the new build, the neutral and color-override
scene medians were 4.134 and 4.070 ms (-1.55%); static export
4.739 and 4.829 ms (+1.89%); rigged export 5.533 and 5.462 ms
(-1.29%). This is small run-to-run variation, not a claimed speedup.
The override fixture retains exactly 24,958 vertices and 46,288
triangles. CPU scene generation is not displayed FPS.
