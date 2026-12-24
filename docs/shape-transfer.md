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
