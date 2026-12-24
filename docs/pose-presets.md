# Original editable pose starting points

Four deterministic joint presets share one implementation across the editor clients: Neutral, Relaxed, Open arms and Step. Each replaces only the existing joint controls as one undoable operation (all 25 axes, including gaze; shape, appearance and facial morph expression are unchanged). An existing pose is never partially blended or silently changed on load. Reapplying the same preset is a no-op and preserves redo. The canonical save format and rig exports are unchanged.

In the browser select the corresponding button in Pose. In the desktop, advance Pose to the Presets page with P or `]`, or move backward with `[` or Back; use its buttons or 5–8. The native Swift and Kotlin app sources expose a Pose menu beside mirror/reset. Subsequent individual joint edits remain available. Step is an authored inspection starting point, not an animated gait, balance simulation or foot-grounding solution.

![Four original poses in front, three-quarter and side software diagnostic views](evidence/pose-presets.png)

The first raised-arm pilot at 65° exposed skin/top intersections around the shoulder. A 35° revision still crossed. The independent strict triangle interior diagnostic scanned 4 proportion presets × 3 outfits at 15°, 18°, 20°, 22° and 25°. All 12 combinations were clear at each angle through 22°; at 25°, three broad-body outfits had 615 strict crossings in total. The final preset uses 22° bilateral raise, 10° elbow bend and 10° hip abduction. The independently exported balanced-body fixtures match the measured 22° scan byte-for-byte. This bounded choice improves the starting pose without changing unrestricted manual pose controls or claiming general collision-free animation. The other three presets were checked in all three outfits on balanced proportions, with zero strict skin/top/bottom crossings. The existing diagnostic ignores touching/coplanar triangles.

All 48 shape/outfit/pose topology and finite-normal cases pass. All 24 final static/rigged GLBs independently validate without errors or warnings; all 12 static-to-rig reconstructions match. The shared core uses one atomic edit and passes the full measured 477/477 lines and 184/184 branch outcomes. Geometry retains 3,399/3,399 lines and 362/362 branch outcomes.

Reproduce the bounded inspection scan with:

```sh
cargo run --release --locked --manifest-path graphics/Cargo.toml --example scan_pose_arms -- target/pose-arm-scan 150 180 200 220 250
python3 graphics/validation/posed_garment_crossings.py target/pose-arm-scan/*.glb
```

[Full angle/shape/outfit crossing measurements](evidence/pose-preset-arm-clearance.json). Generate the ordinary static and rigged fixtures using `export_pose_presets` instead.

## Client verification (Omarchy ARM64)

The browser passed 54 tests each at root, generic subpath and exact Pages URL path (162 total). All 165 generated GLBs independently validated. The new step-pose export and rig reconstruction matches at every path. The shared browser adapter has 115/115 measured lines and 8/8 branches. The Swift/Kotlin host workflows and real software GLES rendering pass with 110 validated GLBs, including 12 new pose-preset exports, six independent pose reconstructions and exact cross-language project/GLB comparisons. The shared mobile ABI/preview measured 227/227 lines and 74/74 branches. Desktop renderer and editor session/panel tests and coverage floors pass (312/312 and 854/854 lines, 50/50 and 130/130 branches); the two actual isolated native walkthroughs are separate.

The inherited Swift storage correction recognizes only a genuinely absent local directory entry as a new project after a read error. A dangling symlink remains protected instead of being silently replaced. This regression failed on the older source and passes after the correction. The repeat Swift/Kotlin host run produced all 110 GLBs, 58 projects, 41 preview packets and 28 camera files byte-identically; no changes to the canonical model or rendered geometry.

The inherited native preview/desktop comparison now builds the actual desktop packer using the same size-optimized release profile as the mobile bridge. This avoids a debug-versus-release floating-point comparison on Apple Silicon without relaxing the original exact vertex and index byte assertions. On this host the 12 Swift/Kotlin representative preview packets (neutral edited character, gaze, blink, neck, arm girth and thigh girth) match the optimized desktop packer exactly. Hosted Apple Silicon reruns remain separately required.

Both isolated native panel and keyboard walkthroughs passed, including the actual preset page, single-edit undo/redo, static and rigged export, exact save/reopen, focus/orbit, and explicit dirty-close handling. All 20 native exported GLBs validate with zero errors/warnings; the two new step-pose rig reconstructions match 23,967 vertices with maximum position difference 1.72e-7 m. Both paths retained their 48 saved project fixtures. No physical mobile GPU or general collision/grounding guarantee is claimed.
