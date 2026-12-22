# Raw wgpu shared studio renderer pilot

![First actual wgpu offscreen pixel output (256×256)](evidence/raw-renderer-pilot.png)

Raw wgpu 31.0.1 verified current against the official crate registry 2026-12-22; Rust stable 1.100.1 meets its MSRV. `graphics/render/` is independent, with committed lock, target-scoped Vulkan/GLES, Metal, DX12, WebGPU/WebGL compile features. Pollster 1.0.3 is a tiny dev-only blocking helper for native GPU tests. No GUI toolkit. The renderer combines the independently authored body and ocular material meshes into a single indexed draw, shares a camera uniform, uses one depth target recreated only on size change, and computes the original studio lighting in WGSL. Host owns device/surface/timing and redraw scheduling. Submit each recorded frame before changing its uniform. Mesh/GPU buffers are created only for a different scene; camera changes do not upload geometry. This is actual wgpu output, not the diagnostic Python rasterizer, but still not a desktop window or a realistic model.

## Evidence, December 22 2026, Omarchy ARM64

Two CPU contracts failed against initial stubs, then passed; three CPU tests including malformed scene rejection pass. Actual offscreen test renders the shared character into a 256×256 sRGB target, confirms foreground pixels, changed pixels after orbit and skin edit and correct 320×256 resized output; invalid zero or oversize target rejected. Local default Vulkan could not enumerate an adapter, so verified **Mesa llvmpipe / GLES software** using per-process EGL environment. No hardware GPU performance claim. CI explicitly checks Mesa software Vulkan; OS builds and Wasm compile are separate from actual rendering device support. Stable Wasm library compile passed locally; WebGPU/WebGL2 browser runtime and desktop window creation remain unverified.

Nightly instrumented software GLES test and CPU tests: gpu.rs 171/171 lines, 10/10 reported branches; lib.rs 70/70 lines, 26/26 branches. WGSL is not LLVM Rust source and is covered instead by wgpu pipeline validation plus pixel checks. No excluded Rust production files. Compiler dependency audit: 133 external locked packages across all targets (74 on aarch64 Linux resolver including dev dependencies); metadata expressions reviewed and new/missing expressions fail CI. No release notices shipped yet; packaging must collect required notices. RustSec local DB commit 5b2b7853b dated 2026-12-19: zero vulnerabilities/warnings reported by cargo-audit 0.23.0. CI refreshes advisory DB. No benchmarks yet.

```sh
cargo test --manifest-path graphics/render/Cargo.toml --locked
cargo check --manifest-path graphics/render/Cargo.toml --locked --target wasm32-unknown-unknown --lib
# controlled Linux Mesa software rendering, not a benchmark
WGPU_BACKEND=gl EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 cargo test --manifest-path graphics/render/Cargo.toml --locked --test offscreen -- --ignored --nocapture
cargo audit --file graphics/render/Cargo.lock
python graphics/render/scripts/check_licenses.py
```

Next: one winit native window, visible raw-wgpu controls, orbit/zoom, editing, save, offline reopen and GLB export, and then the same shared scene via web. Visual quality needs finer human anatomy, skin, hair and clothing; do not claim usability of the complete editor from this test.
