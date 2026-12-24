# Reuse body and structural face shapes

Shape transfer copies only the requested source region from an existing
Formwright project. **Body shape** transfers the same eleven body fields
used by the body-only presets. **Structural face shape** transfers the
eleven editable face identity fields used by the structural face
presets. The smile, jaw opening and eyelid expression fields, all joint
poses and all appearance selections remain those of the receiving
character. Copying either region is one undoable edit.

In the browser's Shape section, select the body or face shape option,
then choose the source project. This is independent of full-project
Open and pose transfer. The source is decoded using the bounded canonical
format; invalid input or an identical region leaves history, viewport
and working bytes unchanged. A newer file selection supersedes an
earlier pending file read. The destination may then be saved or exported
as usual.

For noninteractive native scripting:

```sh
cargo run --locked -p formwright-headless -- copy-shape destination.formwright source.formwright face
cargo run --locked -p formwright-headless -- copy-shape destination.formwright source.formwright body
```

The CLI uses the existing optimistic file-save guard. No new file
format, dependencies or geometry paths are introduced.

The test-first core, CLI and browser model regressions passed, including
one-step undo/redo, rejected invalid regions and files, and no-op history
preservation. All 195 actual browser checks passed (65 per hosting path).
The previous 219 GLBs and 93 project artifacts are byte-identical; all
225 current GLBs independently validate without errors or warnings.
The newly copied shape project exactly matches the CLI reference.
Native/Wasm static mesh comparison bounds are 1.20e-7 position and
1.64e-6 normal; the new skin reconstructions match within 1.55e-7
position and 1.08e-7 normal. All measured core and browser model
line/branch coverage checks pass at 100%.

In the Swift and Kotlin clients, the **Body…** and **Face…** menus
include the corresponding **Copy shape from project…** action. Both
use the existing system file picker, with a bounded source read and
the same shared structural-field selection. Canceling or selecting an
invalid or identical region leaves the working preview and history
unchanged. A successful copy is an unsaved, undoable edit. Ordinary
Open remains a separate document-replacement operation.

All 22 native ABI tests, Swift and Kotlin host tests, Swift app source
parsing, and software GLES checks passed. All 150 native GLBs
independently validated without errors or warnings. The previous 146
GLBs, 77 projects, 32 camera packets and 59 previews are byte-identical.
The two copied-shape projects and static meshes exactly match the
CLI reference, and both preview packets match the native desktop
packer at 26,595 vertices and 147,522 indices. Source ABI coverage
is 227/227 lines and 74/74 branch outcomes with unchanged preview
coverage. Physical-device document picker acceptance is separate.

The native desktop editor also accepts an explicit selective source
at startup (one component per launch):

```sh
cargo run --manifest-path desktop/raw/Cargo.toml --locked -- \
  destination.formwright character.glb --shape-from source.formwright face
```

Use `body` instead of `face` for the body region. The working character
is an unsaved edit until F5 and can be undone using Z. An identical
region opens clean; invalid arguments, regions, or source files are
rejected before creating a window. This is an explicit launch option,
not a desktop file picker. The separate `copy-shape` headless command
can apply both regions noninteractively.

Both focused isolated native-window startup tests passed: face-only
transfer and subsequent body transfer, including invalid argument and
region rejection, exact undo/redo viewport, unsaved baseline, explicit
save, read-only source, clean identical reopen and byte-identical
reopened GLB. All six static/rigged/reopened GLBs validated. The final
combined native project and static mesh match the independent CLI
reference exactly. Both session and panel unit suites passed at
282/282 and 654/654 measured lines, and 20/20 and 112/112 branch outcomes.
