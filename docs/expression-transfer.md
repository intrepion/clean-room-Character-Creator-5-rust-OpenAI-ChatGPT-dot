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
