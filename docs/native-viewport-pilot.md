# Native viewport pilot
The desktop host uses pinned stable winit 0.30.13 and shared raw wgpu 31.0.1; no desktop widget toolkit. The active surface is configured from its adapter. Invalid sizes skip rendering. The host waits for events rather than continuously requesting frames; camera edits reuse the uploaded mesh and character edits regenerate it. No physical-device or calibrated performance measurements are implied.

The original standing model, including eye geometry, remains a rough anatomical pilot rather than a realistic finished human. The window is keyboard/mouse driven with temporary status in the window title. A later slice must implement accessible graphical editing panels in raw wgpu, improve the original asset, and independently inspect the GLB in Blender.

## Local exercise
Omarchy ARM64, Mesa llvmpipe software GLES, debug build, isolated nested headless Wayland session. No physical GPU or user desktop was captured. The test owns the compositor and restricts input to its one identified focused Formwright window. Front/orbit and edited frames contained non-background shaded model pixels; resize at 700×600 and 1050×760 changed the rendered result; shape and skin edits, undo/redo, dirty-close guard, save/reopen and clean exit passed. F6 GLBs exported before and after reopening were byte-identical. Keyboard input was generated through the isolated Wayland virtual keyboard; mouse gestures were not automated. [Four sampled frames](evidence/native-viewport-pilot.jpg).

Run the exact reproducible smoke on Linux with existing sway, grim, wtype, software Mesa, and Python/Pillow:
```sh
cargo build --manifest-path desktop/raw/Cargo.toml --locked
desktop/raw/scripts/wayland-smoke.sh desktop/raw/target/debug/formwright-desktop
```
The test retains evidence in an isolated temporary directory. It does not need or modify the current desktop session. Hosted CI compiles/tests on all three desktop OS families, measures session source coverage, and audits locked dependencies; native hosted window interactions are not yet implemented.

## Coverage and dependencies
The session/controller tests were introduced before implementation; the intentionally missing implementation failed, then three tests passed. 96/98 instrumented production lines and 6/6 branch outcomes in session lib.rs; the missing source line is the defensive invalid-generated-geometry error closure (reported as two uncovered instrumented lines). OS/GPU event adapter main.rs is excluded from the session coverage gate and exercised by the actual window smoke, not reported as 100% covered. The per-file regression gate requires at least the observed fraction and denominator. Further error injection and platform-specific events are planned.

247 external packages across the desktop all-target lock, distinct from runtime linked-library count. Optional Adwaita title/font decorations were removed after a local audit flagged an unmaintained ttf-parser dependency; this eliminated nine locked packages and the warning. No third-party toolkit renders application controls. The final local RustSec audit against the Dec 19 database reported no warnings or vulnerable packages; hosted audit uses the current database. License metadata accepts the explicit MIT alternative for r-efi and reviewed permissive expressions; distribution notices remain separate.
