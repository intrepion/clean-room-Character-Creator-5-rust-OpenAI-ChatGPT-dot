# Selective expression transfer

A validated saved character can provide its smile, jaw opening and eyelid
closure to a different character without replacing structural face or body
morphs, joint pose (including eye gaze), appearance, or the source project.
The shared editor treats a changed expression as one undoable edit; an
identical expression does not disturb pending redo. The canonical project
encoding is unchanged.

The headless interface supports:

```sh
cargo run --locked -p formwright-headless -- copy-expression destination.formwright source.formwright
```

Both projects must decode successfully. The destination is written with the
existing conflict-safe storage guard only if the expression changes. A
missing or malformed source leaves the destination untouched. The source
remains read-only; copying from the same project is a no-op.

Initial verification: 39 editor, 9 pose, 32 CLI and 7 storage tests passed;
Clippy passed; measured engine 589/589 lines and 232/232 branch outcomes,
headless 193/193 lines and 82/82 branches, storage 76/76 lines and 12/12
branches. Browser and native editor exposure are subsequent work.

The browser Expression panel now accepts a source project directly. It
uses the same bounded, generation-checked import path as pose and shape
transfer. The destination remains undoable, and unchanged/invalid copies
do not trigger a redraw. Targeted actual browser tests for expression,
pose and shape transfer passed at the Pages subpath, including exact
offline reload. All six exported static/skinned GLBs validated and three
rest-pose reconstructions matched. Native bridge/panel parity and the
full integrated browser matrix remain pending.

Native mobile editor menus now expose "Copy expression from project…" in
the existing document picker. Both Swift and Kotlin call the bounded
shared Rust ABI. A focused host smoke executed the expression transfer
assertions also added to the full native language suite: invalid and
identical copies preserve edits, preview and redo; the successful copy
is a single undoable edit. Swift and Kotlin produced byte-identical
project files, static/rigged GLBs and preview packets. All four GLBs
validated, skin reconstruction and preview/export comparison matched;
23 Rust mobile tests and Clippy passed with ABI 241/241 lines and 84/84
branch outcomes, preview 57/57 lines and 30/30 branches. Swift app source
parsed. This is not a physical mobile document-picker or APK/simulator
launch verification; full native matrix remains pending.

For desktop, start the editor using an explicit optional source:

```sh
formwright-desktop destination.formwright character.glb --expression-from source.formwright
```

The copied expression is an unsaved edit. F5 saves, Z undoes, Y redoes;
an identical source opens cleanly. Malformed or missing source paths
are rejected before creating the window. A focused real-window smoke
under isolated software GL/Wayland verified undo, redo, save, exact
reopen, export and clean close. The saved destination matched the
headless operation byte-for-byte; source remained unchanged. Three
GLBs validated and the copied rig reconstructs within floating-point
tolerance. Desktop session coverage is 293/293 lines and 20/20 branches;
panel coverage remains 654/654 lines and 112/112 branches. Full
cross-platform integration is pending.
