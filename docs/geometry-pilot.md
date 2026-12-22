# Original bust geometry pilot (#4)

![Independent software diagnostic: neutral and varied bust viewed front, three-quarter and side](evidence/bust-pilot.png)

The pilot is a closed, indexed head/neck/shoulder control surface, not a finished realistic human. It has 7,083 vertices (including UV-seam duplicates), 14,016 triangles, one material and one indexed primitive. 19 original authored anatomical ring profiles, cubic interpolation, smooth area-weighted normals, rear UV seam, and local continuous facial-landmark deformation. The model is intentionally a low-detail sculpt: visibly separate eyes, eyelids, distinct ears, mouth cavity, textures, hair, full body and rigging remain to be authored. The diagnostic render exposes those shortcomings, rather than hiding them. The first usable milestone remains incomplete.

Morph-linked geometry: height, shoulder width, head width, jaw width, nose width, eye spacing, brow height, chin depth. Skin ID maps to an original linear-RGB palette. Other logical fields are preserved in the project but do not yet modify this bust. GLB exports baked geometry/UVs/normals and PBR skin material (no rig or GLB morph target list). Geometry is presentation data; state fingerprints remain based on integer model parameters, not platform float trigonometry.

## Evidence (Omarchy ARM64, 2026-12-22)

- 3 initial contract tests failed against stubs, then passed. Welded UV seam has closed consistently oriented manifold topology (edge incidence = 2, Euler characteristic = 2, positive signed volume); all normals finite and unit, UVs bounded; independent morphs differ and preserve connectivity/UVs.
- Geometry release build, Clippy, locked tests and Wasm compile; nightly coverage 188/188 lines, 6/6 reported branch outcomes for production geometry. `export_bust` is a research example, not measured by library coverage; exercised with actual files in CI, including refused overwrite. No production geometry exclusions.
- Khronos glTF Validator 2.0.0-dev.3.10 (latest released tag verified 2026-12-22; the release is version-labelled dev): both files zero errors/warnings, one informational unused TEXCOORD_0 because textured skin will come later. Default and variant exports 395,944 / 395,952 bytes. Validator is a pinned Apache-2.0 dev-only npm dependency; audit found zero vulnerabilities locally, Node 26.15.1 LTS host. No third-party Rust dependencies added. Blender unavailable on Omarchy, so no Blender import claim.
- Independent Python GLB parser and software diagnostic rasterizer used to inspect six views. Not the final raw wgpu renderer and not a benchmark. Diagnostic is generated from exact exports, no third-party character assets or images. This pilot's original preview is CC0; code remains MIT.

## Reproduce

```sh
mkdir -p target/geometry-review
cargo run --locked -q -p formwright-headless -- new target/geometry-review/neutral.formwright
cargo run --locked -q -p formwright-headless -- new target/geometry-review/variant.formwright
cargo run --locked -q -p formwright-headless -- set-morph target/geometry-review/variant.formwright head-width 600
cargo run --locked -q -p formwright-headless -- set-morph target/geometry-review/variant.formwright jaw-width -700
cargo run --locked -q -p formwright-headless -- set-morph target/geometry-review/variant.formwright nose-width 800
cargo run --locked -q -p formwright-headless -- set-appearance target/geometry-review/variant.formwright skin 4
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_bust -- target/geometry-review/neutral.formwright target/geometry-review/neutral.glb
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_bust -- target/geometry-review/variant.formwright target/geometry-review/variant.glb
npm ci --ignore-scripts --prefix graphics/validation
node graphics/validation/validate.mjs target/geometry-review/neutral.glb target/geometry-review/variant.glb
# Optional diagnostic; needs Python NumPy and Pillow, not application dependencies.
python graphics/validation/render_diagnostic.py target/geometry-review
```

No timings or resource usage measured; binary and dependency counts will be compared using the later benchmark workspace. Next author anatomically credible full-body topology and face detail, then build raw wgpu viewport and offline interaction/export acceptance.
