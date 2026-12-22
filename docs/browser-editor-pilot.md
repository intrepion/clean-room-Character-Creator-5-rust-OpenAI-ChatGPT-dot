# Browser editor pilot

Astro 7.5.3 (official npm registry checked 2026-12-22), TypeScript 7.1.2,
Node 26.15.1, Rust stable 1.100.1, pinned official wasm-bindgen 0.2.130
(release verified upstream). The shared Rust engine, original scene and raw
wgpu renderer are compiled to WebAssembly. Astro produces a static page,
native HTML controls and a small JavaScript adapter; no framework recreates
the domain logic. The current WebGL2 software renderer is the safe default.
An explicitly experimental WebGPU route, ?backend=webgpu, attempts WebGPU and
falls back on initialization error. Chromium on Omarchy negotiated WebGPU, but
actual canvas captures were blank even after repeated redraws; therefore the
WebGPU visual acceptance is **not passed**. It is not the default.

The window provides labeled sliders for all 12 morphs, skin and eye options,
undo/redo, pointer orbit, scrolling/keyboard zoom, local save, GLB download
and canonical project download. Sliders commit on change. The Rust render
adapter only uploads geometry when the actual character changes. Redraws
are requested only for edits, camera changes and canvas resize. No physical
GPU/frame-time or full accessibility-certification claim is made.

Local project save uses a canonical 44-byte Rust snapshot in localStorage;
a stale tab with a different observed previous snapshot is refused, and edits
remain downloadable; localStorage is not a transactional multi-tab database.
Invalid or unavailable saved data is preserved instead of replaced. The
service worker, installed app shell, portable project import/recovery UI,
and actual offline reload without a network connection are next steps.
This is not a deployed PWA.

![Browser pilot running in isolated Chromium](evidence/browser-editor-pilot.png)

## Exact browser exercise

On Omarchy ARM64 Chromium in a clean Playwright context with ANGLE SwiftShader
software graphics and loopback static HTTP, two tests passed at the root and
at /formwright/. Actual model pixels were verified in front, edited, orbit,
small-screen resize, and default captures. The tests exercised keyboard
morph changes, skin changes, orbit, undo/redo, save/reload, identical
44-byte project bytes and identical GLB bytes before and after reload, and
stale-tab save conflict. Root/subpath downloaded GLBs were independently
validated by Khronos glTF Validator: zero warnings and errors, five unused
UV informational messages, 26,076 triangles. Blender import has not been
verified.

Run after the README's build sequence (use an existing Chromium binary or
install Playwright's pinned browser in a test environment):
```sh
cd web
FORMWRIGHT_CHROMIUM=/usr/bin/chromium npm test
FORMWRIGHT_BASE=/formwright/ npm run build
FORMWRIGHT_BASE=/formwright/ FORMWRIGHT_CHROMIUM=/usr/bin/chromium npm test
```

Two native model integration tests started with a missing-model failure then
passed. The model adapter has 47/47 measured source lines and 6/6 branch
outcomes; the GPU/DOM adapter is covered by runtime tests, not native LLVM.
Native and Wasm Clippy checks and TypeScript checks passed. CI runs the same
root/subpath browser tests on a hosted runner, covers the model, and audits
locked dependencies.

## Dependencies and build size

The local RustSec audit reported no findings against its Dec 19 database.
The official npm audit on the original pinned Astro tree found five advisory
entries via svgo/css-select/css-what/domutils (including high severity).
Astro 7.5.3 and svgo 4.1.0 were latest stable, but svgo's dependency ranges
did not yet choose the fixed major versions. Explicit npm overrides select
css-select 7.0.0, css-what 8.1.0, domutils 4.1.2; these exact official versions
passed the build, an actual SVG optimization, browser tests and npm audit
(0 vulnerabilities). Revisit overrides when upstream ranges update.
The npm lock includes optional LGPL image-build binaries and MPL CSS build
tools pulled by Astro; these are tools only, not shipped in the output.
The static output contains only original HTML/icon, bundled JS and Rust
Wasm (no sharp/libvips or lightningcss native libraries). The Rust lock's
external entries use reviewed permissive expressions; distribution notice
review is still required before public release.

The exact release build after wasm-bindgen removes the optional name section,
preserving target features: 2,498,090-byte Wasm (876,249 bytes gzip sample),
64,693-byte JS, plus HTML/favicon. Size is a local artifact measurement, not
network timing. Use a separate benchmark plan before optimization. No public
Pages deployment or application release is performed in this pilot.

Follow-up: [offline PWA and project import pilot](browser-offline-pilot.md)
implements and verifies those previously open browser features locally.
