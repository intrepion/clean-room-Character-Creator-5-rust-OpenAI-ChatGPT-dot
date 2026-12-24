# Reuse a pose across original characters

A pose can be copied from an existing Formwright project into the
working character without importing its body, facial structure,
expression or appearance. All 27 joint values are transferred together
as one undoable edit, including neutral joint values. The target's
original proportions, face, skin, clothing, hair and expressions
remain unchanged. The source file is never modified.

In the browser's Pose section, choose **Copy pose from a project file**.
This reads the bounded, checksum-validated canonical project locally
and is not the full-project Open action. An unchanged or invalid pose
causes no edit, and a later file selection supersedes an earlier
asynchronous read. After copying, save locally or download the working
project and export its posed model as usual.

For native scripting, the CLI can copy the same validated pose between
local project files using the existing optimistic-concurrency save:

```sh
cargo run --locked -p formwright-headless -- copy-pose destination.formwright source.formwright
```

No new file format, runtime dependency, or geometry/rig change is
introduced. Older project formats are accepted by the existing decoder;
the destination continues to use its canonical format.

The test-first engine, CLI and browser regressions passed. The CLI
rejects a missing or invalid source or a locked destination without
changing either file. Browser tests exercise invalid and oversized
input, identical-pose no-op without redraw, single-step undo/redo,
and offline save/reopen. All 192 real browser checks passed (64 per
hosting path). The 213 prior GLBs and 90 prior project artifacts are
byte-identical; all 219 current GLBs validate without errors or warnings.
The copied project exactly matches the CLI snapshot. Native versus
WebAssembly static geometry matches within 5.97e-8 position and 3.40e-6
normal components; all three new rig reconstructions match within
1.85e-7 position and 1.15e-7 normal components. Engine and browser model
coverage remain 100% of measured lines and branches.

On native Swift and Kotlin clients, open the **Pose…** menu and choose
**Copy pose from project…**. The existing system document picker reads
only the selected file; cancellation, invalid input and identical joint
values leave the current character and preview unchanged. A successful
copy refreshes once and is one undoable, unsaved edit. The full-project
Open command retains its separate confirmation behavior. Both mobile
adapters use the same bounded shared Rust operation through the
additive C/JNI entry point; the existing ABI version and project
format remain unchanged.

The 21 native ABI tests passed, including null handles and buffers,
zero-length, oversized and corrupt projects, no-op and exact
undo/redo. Source coverage is 208/208 lines and 64/64 branch outcomes,
with unchanged preview coverage. Swift and Kotlin host walkthroughs,
Swift app source parsing and software GLES verification passed. All 146
host GLBs validated; the previous 142 GLBs, 75 projects, 32 camera
packets and 57 preview packets remain byte-identical. Both new copied
projects and static exports match the independently produced CLI
reference, and both preview packets match the desktop packer exactly at
25,431 vertices and 141,246 indices. The new native rig reconstructions
match the static meshes within the established independent tolerances.
Physical mobile file-picker acceptance is separate.
