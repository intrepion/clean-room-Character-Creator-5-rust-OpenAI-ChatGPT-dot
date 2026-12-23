# Editable structural face starting shapes

Four independently authored browser starting shapes use the existing
head, jaw, nose, eye spacing, brow height, chin, mouth, ear, eye opening
and lip fullness controls: Neutral face, Soft, Angular and Narrow.
They are starting points, not demographic classifications. The entire
preset is a single undoable operation; the body, skin, hair, outfit,
pose and the three expressive fields (smile/frown, jaw opening and lid
closure) remain unchanged. Individual sliders stay editable, and a
no-op selection preserves redo and reference preview. No file format,
network requirement or runtime dependency changes.

![Four original starting face shapes seen from the front and profile](evidence/face-presets.png)

Independent diagnostics show different head/jaw outlines, brow
placement, nose projection and lip profiles. This is still an early
stylized sculpt, not a claim of realistic-human acceptance or Blender
import. All four share the exact rest-cage indices and UVs.
Geometry tests cover the four starting shapes and all 48 combinations
of presets, hair and outfits with compound height, chest, expression
and pose changes. Eight independent neutral-pose static/rigged GLB
exports pass Khronos validation without errors or warnings; independent
skin reconstruction agrees within 0.087 micrometres. The neutral export
matches the previous default.

Engine and browser-model regressions failed on the missing APIs and
passed after implementation. They cover selective preservation, atomic
undo/redo, invalid indices, no-op and canonical snapshot exactness.
Engine source 430/430 lines and 184/184 branches; browser model 110/110
lines and 8/8 branches. Existing coverage floors remain or increase.
Desktop/mobile preset controls remain separate follow-up work.

The browser workflows use a separate context per face, keeping exact
saved-byte undo/redo/reset assertions while avoiding Chrome's observed
consecutive-download timeout in the combined test. During independent
Wasm/native comparison, the first Narrow preset exceeded the existing
unit-normal tolerance on one hair vertex (1.028e-5). The slightly more
moderate head-width setting (-400 instead of -450) keeps the narrow
profile distinct while the original comparator passes for all three
non-neutral shapes. Maximum position delta 0.239 micrometres,
maximum unit-normal delta 9.090e-6, exact UVs and indices. No validation
threshold was changed.

Final direct browser runs passed all 48 tests at each hosting path
after the narrowed-shape adjustment. All 132 previously exported
project/GLB artifacts stayed byte-identical. Nine new outputs per
path (three project/static/rigged sets) match each other exactly
across the two paths. All twelve new GLBs validate without errors
or warnings. The targeted exact native/Wasm comparison passed.


## Native editor adapter

Select the Face shape group (G cycles All → Body → Face). The existing
four header buttons now show NEUT/Q, SOFT/W, ANG/E and NAR/R while the
Face group is selected; in All and Body the original proportion presets
remain at the exact same coordinates. Q/W/E/R are restricted to Face
mode, and both UI paths invoke the same shared atomic editor command.
Session and panel tests passed at three window sizes, including selective
undo/redo and no-op reference behavior. Session source coverage is
247/247 lines and 20/20 branches; panel 584/584 lines and 106/106
branches. Both isolated software-rendered native GUI workflows passed (panel and
keyboard). All 54 previously exported project/GLB artifacts match their
respective earlier runs byte for byte; the three new face preset projects
match across the panel and keyboard workflows. Renderer and desktop tests
and desktop Clippy passed. No physical GPU or mobile app check is claimed.

![Native Face presets](evidence/native-face-presets.png)

The mobile bridge exposes a bounded face-preset index through C ABI,
Swift and Kotlin/JNI, independent of the original body preset index.
All 15 Rust mobile tests and both host workflows passed, including
invalid indices, preserved height and expression, and exact undo.
Three new project and GLB pairs match byte-for-byte between Swift and
Kotlin. All six GLBs independently validate; all 207 previous host
artifacts remain byte-identical. ABI coverage is 163/163 lines and
40/40 branches, preview 57/57 and 30/30. Native mobile menu integration
and actual device runtime verification remain pending.

## Mobile editor menu

The iOS and Android app sources add a clearly labeled Face… menu to
the existing body-preset row. The menu offers the same four structural
face shapes and uses the shared session operation; the original
Base/Tall/Broad/Compact shortcuts are retained. No extra tool row
reduces the viewport, and the controls have a descriptive accessibility
label. Swift app source parsing passes. The prior Swift/Kotlin host
tests validate the exact selected indices, but Apple/Android SDK app
builds, touch menus and physical-device rendering are still pending.

After updating Narrow to the verified cross-platform setting, the final
Swift and Kotlin host workflows both passed. Each of the three non-neutral
projects is byte-exact with its browser counterpart, the unchanged
cross-platform static comparator passes all three, and all six native
GLBs validate without errors or warnings. Every one of the 207 prior
project, GLB, preview and camera files remained byte-exact.

The integrated tree with the inherited transactional save protections
also passed 53 browser checks at each hosting path. All 150 corresponding
direct project and GLB outputs were byte-identical.
