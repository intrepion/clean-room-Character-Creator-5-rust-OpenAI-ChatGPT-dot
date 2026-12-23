# Exact browser editing precision

Each morph stores integer units from −1000 to +1000. Each pose stores
tenths of a degree. Previously the browser ranges snapped values to 100
or 50 unit increments, so valid project values from another client
could be rounded in the control display even though the model retained
them.

Range inputs now use the exact stored unit. Dragging can select finer
values, ordinary arrow keys retain the previous coarse increments
(100 for shape, 50 for pose), and Shift+arrow moves one unit (one tenth
of a degree for pose). Home/End still select the field limits. Bound
clamping preserves the existing undo stack when no edit is possible.

The test originally failed with lip fullness 200 instead of 101.
It now verifies 101 shape units and −5.1° head yaw, undo/redo, exact
saved snapshot, reload, import, and no-op preservation at a limit.
No model, schema, renderer, dependencies, or exporter changes.

All 48 real Chromium checks passed across root/subpath hosting,
including offline recovery; all 48 previous project/export artifacts
are byte-identical. The new off-grid exports are also byte-identical
between both paths. All 42 GLBs passed the independent validator with
zero errors/warnings. Independent skin reconstruction matched within
0.14 micrometers. TypeScript and the cache policy coverage gate passed.

The JavaScript bundle grows by 366 bytes (140 bytes gzip in this
local build). The Rust/Wasm source is unchanged; the same-worktree
red/green builds use the same Wasm asset. No new runtime dependencies.
