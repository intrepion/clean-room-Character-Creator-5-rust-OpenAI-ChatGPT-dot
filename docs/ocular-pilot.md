# Original ocular geometry pilot

![Neutral hazel and blue variant eye geometry in fixed lighting and three views](evidence/ocular-pilot.png)

Two ocular globes are each continuous spheres across their sclera, iris and pupil material bands. Globe normals are analytic; lids are preliminary skin-color annular patches following an almond aperture, sampling the deformed face itself. The atlas is not production UV charting and the eyelids are not welded to the face; no tear ducts, eyelashes, blink deformation, corneal optics or realistic skin texture yet. Actual inspection shows improved eye color and inset compared with bare orbital recesses, but the face is still a crude control cage and not realistic. Further work on nose, mouth, ears, lids and skin is required. Full human editor acceptance remains incomplete.

The geometry sampler filters triangle candidates into a small eye-region patch before projecting each lid vertex, avoiding full-body triangle scanning for each sample. Added six ocular palette selections tied to the shared project appearance field. Eye spacing moves the sampled center and morphs preserve a stable material topology. Materials are independent mesh primitives for later renderer integration and GLB exchange. The generalized exporter replaces duplicate single-material serialization; the previous neutral bust and body GLBs were reproduced byte-for-byte.

## Verification on Omarchy ARM64

- Red-to-green ocular integration tests; 14 total geometry tests (including 3 direct sampler/error-path unit tests). Paired globe surfaces weld into two closed spheres across materials, finite/unit normals, fixed geometry for color changes; spacing changes geometry; all-min/all-max logical morph combinations export. Zero third-party Rust dependencies.
- Nightly coverage for production source: body.rs 236/236 lines and 22/22 branches, lib.rs 170/170 and 4/4, scene.rs 331/331 and 34/34 reported outcomes (unit tests also instrumented in the scene file). The lib.rs denominator decreased only because shared GLB serialization moved to scene.rs; both files retain the 100% floors and source inventory gate. Clippy, formatting and Wasm compile. No coverage exclusions added beyond the existing research examples.
- Both refined sample GLBs passed Khronos validator with zero errors/warnings: 13,482 vertices, 26,076 triangles, 5 primitives/materials, 748,728 and 748,736 bytes. No Blender import or production wgpu rendering verified. Diagnostic independently parses all material primitives and renders fixed front/40°/profile views, not a benchmark or production renderer. Original generated artwork CC0.

## Export and inspect

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_character -- person.formwright person.glb
node graphics/validation/validate.mjs person.glb
```

For diagnostic views create `neutral.glb` and `variant.glb` from the standing body fixture (see standing-body-pilot), change variant eye color to 1 using headless CLI, export with `export_character`, and run `python graphics/validation/render_diagnostic.py DIRECTORY --head` or `--body`. No prior output is overwritten.
