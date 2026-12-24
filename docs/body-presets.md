# Independent body starting shapes

Balanced body, Longline body, Broad body and Compact body provide the
body-region subset of the existing original proportion presets. Unlike the
whole-shape presets, these leave structural face and expressive morphs
untouched. Skin, eyes, hair, clothes, authored joint pose and camera remain
independent. All body fields stay individually editable. Selecting a body
starting shape is one undoable action; selecting the unchanged shape is
not a new history entry. No project format, geometry algorithm or runtime
dependency changes.

The web editor exposes four labelled body buttons. In the desktop Body
group, the header buttons and Q/W/E/R shortcuts apply the four presets.
All and Face retain their previous behavior. Swift and Kotlin mobile
sources expose the same bounded choices through the shared Rust ABI.

![Original angular face before and after the Broad body starting shape, front and side](evidence/body-only-presets.png)

The image uses an independent software rasterization of two exports from
the same authored project, keeping the original face and pose fixed. The
Broad export is byte-identical to the actual native panel export. The
body silhouette is still a stylized pilot, not photorealistic human or
Blender acceptance.

## Verification

Test-first engine and adapter checks cover all four selective presets,
including atomic undo/redo, invalid indices and no-op behavior. Production
line/branch coverage: engine 532/532 and 202/202; browser model 128/128
and 8/8; mobile bridge 192/192 and 54/54; desktop session 262/262 and
20/20, panel 647/647 and 112/112. Existing measured floors remain at 100%.

The three browser hosting paths passed 60 tests each (180 total); 201
browser GLBs validated with zero errors or warnings. The 65 preceding GLBs
and 27 preceding projects at each path remained byte-identical. Swift and
Kotlin host verification and software GLES checks passed, including 134
mobile GLBs. Browser/mobile body-only project bytes match; independent
static and rigged comparisons pass the existing tolerances. Native SDK
and physical device UI acceptance are not claimed by host testing.

Both actual native panel and keyboard walkthroughs passed, with 18 prior
GLBs unchanged in each mode (28 panel and 27 keyboard projects unchanged).
The newly exported body-only project, static GLB and rigged GLB are
byte-identical across both modes; the static GLB also matches the
independent CLI export exactly. All native exports pass Khronos
validation. Independent skin reconstruction matches 24,854 vertices,
with maximum position error 0.145 micrometres and normal error 1.15e-7.
The smoke test binds fresh exports to the active reopened window's output
path and preserves/restores earlier exports, preventing stale artifacts
from satisfying the body-only check.
