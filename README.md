# Formwright

Original, offline-first human character studio, inspired by the workflow of Character Creator 5 but independently designed and implemented. This is an early **native viewport pilot**, not yet a complete character editor. The original standing body and eyes can be viewed, edited and exported to GLB. A [head-and-shoulders camera view](docs/face-framing.md) makes the face easier to inspect. [Focused hand views](docs/hand-framing.md) follow the displayed character’s hand positions in desktop, browser and mobile-client sources. [Focused foot views](docs/foot-framing.md) let desktop and browser users inspect each posed foot. The [lower-body view](docs/lower-body-framing.md) follows both posed legs. An [orthographic inspection mode](docs/orthographic-view.md) and [three studio lighting presets](docs/studio-lighting.md) supports proportion comparison without perspective distortion. A [session-only reference comparison](docs/reference-preview.md) previews an earlier character without changing saves or exports. Four [original proportion presets](docs/proportion-presets.md) provide editable starting shapes without changing appearance or pose. Four [body-only starting shapes](docs/body-presets.md) and [transfer of body or face shapes between projects](docs/shape-transfer.md) also preserve the authored face and expression. The browser offers four [original structural face starting shapes](docs/face-presets.md), independent of body and expression. A first graphical editing panel exposes all 25 morphs, including [independent arm length](docs/arm-length.md), [neck width](docs/neck-width.md), [upper-arm girth](docs/upper-arm-girth.md), [thigh girth](docs/thigh-girth.md), [ribcage depth](docs/chest-depth.md) and [independent lip fullness](docs/lip-fullness.md), [soft lip pigment](docs/lip-pigment.md), a [signed smile/frown control](docs/smile-expression.md), and [signed jaw opening](docs/jaw-opening.md), [lid closure and alert expression](docs/lid-closure.md), skin and eye palettes, four original sculpted hair choices with [independent color overrides](docs/hair-color.md), three original fitted outfit choices with [independent top and trouser colors](docs/garment-colors.md), [single-field reset](docs/reset-field.md), [native fine adjustment](docs/native-precision.md), [shared body and face groups](docs/shape-groups.md), save and export. [Outfit pilot](docs/original-outfits-pilot.md) with [original fabric hem and side-seam color detail](docs/garment-tints.md) and [hair pilot](docs/original-hair-pilot.md) with [mirrored swept crown parts](docs/hair-part.md) and [continuous sculpted lock flow](docs/swept-hair-flow.md), now with a [smooth clipped hairline](docs/refined-hairline-pilot.md) with a [tapered scalp edge](docs/hairline-taper.md) and [shallow frontal contour](docs/frontal-hairline.md). Connected hands now include four distinct fingers and an opposing thumb on each side. [Hand topology pilot](docs/connected-hand-pilot.md), with [original palm contours](docs/palm-contours.md), [subtle original nail-bed pigment](docs/nail-beds.md) and [original distal nail plates](docs/nail-plates.md). Both feet now have [connected toes](docs/connected-foot-pilot.md), [rounded toe proportions](docs/toe-profile.md) and [original toenail plates](docs/toe-nails.md), plus [sculpted plantar arches and heel pads](docs/foot-arch.md). The legs have [original patella, shin, calf and Achilles contours](docs/leg-relief.md). Subtle [bind-space skin coloration](docs/limb-tints.md) extends to knees, elbows and hands. [Integrated eye sockets](docs/eye-sockets-pilot.md) now open actual skin apertures with better lid shading, plus [individually tapered upper lashes](docs/upper-lashes.md) and [subtle original lower lashes](docs/lower-lashes.md). Original ear relief adds a raised outer rim and recessed inner bowl. [Ear relief pilot](docs/ear-relief-pilot.md) with [localized conchal pigmentation](docs/ear-pigment.md). [Original brows, lip contours and smoother ear silhouettes](docs/facial-landmarks-pilot.md) are included, with [individual feathered eyebrow strokes](docs/brow-strands.md) and [denser tapering brow ribbons](docs/brow-density.md), including [paired philtral relief](docs/philtrum-refinement.md), [defined nasal base and alar folds](docs/nasal-detail.md), [expressive nasolabial contour](docs/cheek-fold.md) and [original cheekbone contours](docs/cheek-relief.md), [bilateral lower-orbit relief](docs/under-eye-relief.md), [original asymmetric eyelid arcs](docs/lid-contour.md) with [shallow sculpted lid rolls](docs/lid-fold-relief.md), [subtle original sclera pigment](docs/sclera-pigment.md), plus a [defined lower jaw and neck transition](docs/mandible-refinement.md). [Pose controls](docs/static-pose-pilot.md) offer [browser pose regions](docs/pose-regions.md), [editable pose starting points](docs/pose-presets.md), and [pose transfer between projects](docs/pose-transfer.md). Rotate and [tilt the head](docs/head-pitch.md) in pitch and [roll](docs/head-roll.md), bend or raise each arm; a [37-joint skinned GLB export](docs/eye-gaze.md) preserves the authored hierarchy and pose, including coordinated eye gaze. An [optional expression rig](docs/expression-rig.md) exports editable eyelid shape targets. The [experimental rest cage](docs/cage-morph-export.md) exports fixed-topology minimum/maximum targets for any one selected shape field. Further detailed anatomy, realistic hair styling and cloth simulation, assistive-technology support, mobile clients and server remain unfinished. A local WebGL2 browser editor with installable offline PWA support is available as an early pilot.

## [Try the browser editor](https://intrepion.github.io/clean-room-Character-Creator-5-rust-OpenAI-ChatGPT-dot/)

The early offline-first browser pilot is deployed from main via GitHub Pages.
No server or account is required.

## Run the foundation

Install [Rust](https://rustup.rs/) first. The checked-in toolchain selects stable 1.100.1. Windows, macOS and Linux use the same commands.

```sh
cargo build --locked --workspace
cargo run --locked -p formwright-headless -- new person.formwright
cargo run --locked -p formwright-headless -- set-morph person.formwright height 500
cargo run --locked -p formwright-headless -- set-appearance person.formwright skin 4
cargo run --locked -p formwright-headless -- inspect person.formwright
cargo run --locked -p formwright-headless -- replay fixtures/basic.replay
```

`new` refuses an existing project. The project contains a versioned snapshot of 25 shape parameters, seven appearance selections and 27 pose axes. Existing projects retain canonical v1–v6 bytes until an expression is edited; v7 records the smile/frown field. A non-default independent hair color uses v8, and independent clothing colors use v12, jaw opening uses v13, and non-neutral eye gaze uses v14, and non-neutral lid closure uses v15, and non-neutral neck width uses v16; coiled crop uses [V21](docs/format.md#v21-coiled-crop-hairstyle), rounded bob uses [V22](docs/format.md#v22-rounded-bob-hairstyle), independent head pitch uses [V23](docs/format.md#v23-independent-head-pitch), and independent head roll uses [V24](docs/format.md#v24-independent-head-roll); clearing newer edits returns the exact applicable prior format. `inspect` prints all values and the canonical fingerprint. Work offline. Use a local filesystem supporting hard links and atomic rename (not a cloud-sync folder or network share). Keep copies of important work. If a crashed writer leaves a `.lock`, confirm no writer is active before removing that lock; don't delete or overwrite the project.

## Export an original bust

From the repository root after creating a project:

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_bust -- person.formwright person.glb
```

The GLB is an independently validated static snapshot of a basic original head/neck/shoulders with eight active shape parameters and skin color. It deliberately does not yet meet photorealism or full-human acceptance. See [geometry pilot and diagnostic views](docs/geometry-pilot.md). For original unposed body/shape cages, an [experimental opt-in paint atlas](docs/paint-atlas.md) provides independent non-overlapping UVs while preserving the original geometry and morph data. The [optional static character skin atlas](docs/character-skin-atlas.md) transfers the same paint coordinates and matching original texture to the complete unposed export.

### Optional textured character export

Use the [one-command development texture exporter](docs/textured-export-workflow.md) to create a verified original static, rigged or expression-ready GLB with the base skin bake, optional roughness or fine pigment variation, and lossless compression. This is offline tooling, not yet a texture viewport feature.

## Native viewport pilot

```sh
cargo run --manifest-path desktop/raw/Cargo.toml --locked --release -- person.formwright person.glb
```

An existing project opens automatically; a new path starts a neutral character. Use the panel’s shape −/+ buttons, skin/eyes palette buttons, undo/redo, and save/GLB export. Alternatively Tab selects a shape; +/− adjusts it; 1/2/3/4 cycle skin/eye colors, outfits and hair; T/L cycle top/trouser colors; [M mirrors and N resets the pose](docs/pose-tools.md); P or `]` advances through pose pages; `[` and the Back button go to the preceding page, 5–9 step through the visible pose angles (5–8 on the hand page) (click a pose label to reset it); B/H frame body/face; J/K frame left/right hand; U/I frame left/right foot; D frames lower body; O toggles orthographic projection; arrow keys and drag orbit; Page Up/Down and scroll zoom; Z/Y undo/redo; COPY/F4 [saves a non-overwriting recovery copy](docs/native-recovery-copy.md); SAVE/F5 saves; RELOAD/F12 [safely reloads the saved project](docs/native-safe-reload.md) when clean; F6 exports the explicit GLB path without overwriting; F7 exports a skinned sibling with .rigged.glb suffix; F8 sets the reference, F9 toggles the reference view; CAGE/X exports a separate unposed, unclothed shape cage for the selected field without overwrite. Escape/close refuses unsaved changes unless you choose F10 after the warning. See [graphical panel evidence and limitations](docs/native-panel-pilot.md) and the earlier [viewport evidence](docs/native-viewport-pilot.md).

## Browser editor pilot

With Node 26.15.1, Rust 1.100.1, the wasm32-unknown-unknown Rust target, and wasm-bindgen CLI 0.2.130 available:

```sh
cd web
npm ci --ignore-scripts
scripts/build-wasm.sh
npm run build
python3 scripts/serve.py 4368
```

Open http://127.0.0.1:4368/ in a browser. Use the labeled shape sliders,
skin/eye/hair/outfit selectors, pose sliders, orbit/zoom controls, undo/redo and local save. Download a
canonical project or GLB. See [browser editor evidence](docs/browser-editor-pilot.md). Hold Shift while using a slider’s arrow keys for [fine editing](docs/browser-precision.md).
The WebGPU backend is experimental with a checked startup probe and verified WebGL2 fallback; WebGL2 is the default. See [GPU recovery evidence](docs/browser-webgpu-fallback.md). Offline installation and portable project opening are verified locally. The same static build is deployed to GitHub Pages after browser checks pass. See [offline and update behavior](docs/browser-offline-pilot.md).

## Native mobile editing bridge

[Fine mobile adjustments](docs/mobile-precision.md) preserve exact stored values and render packets. The [native bridge pilot](docs/mobile-bridge-pilot.md) provides real Swift and Kotlin/JNI host interoperability using the shared editor and GLB exporter. The Android application source and disposable APK recipe are described in the [Android app pilot](docs/android-app-pilot.md); hosted APK compilation and static inspection passed for the merged mobile milestone, while device runtime verification remains outstanding. The [iOS Metal editor pilot](docs/ios-app-pilot.md) includes the native app source and a disposable simulator build/test recipe; its Swift host session and Rust mobile archives are verified, and the merged mobile milestone passed hosted Apple SDK compilation and simulator Metal pixel verification. Physical device interaction remains separate.

## Checks

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
rustup target add wasm32-unknown-unknown
cargo check --locked -p formwright-engine --target wasm32-unknown-unknown
python scripts/check_replay.py
python scripts/check_dependencies.py
```

For coverage, install the pinned nightly/tool and run the report and per-file gate. The nightly is never used for shipping builds.

```sh
rustup toolchain install nightly-2026-12-18 --profile minimal --component llvm-tools-preview
cargo +1.100.1 install cargo-llvm-cov --version 0.9.4 --locked
cargo +nightly-2026-12-18 llvm-cov --locked --workspace --branch --json --output-path target/coverage.json
python scripts/test_check_coverage.py
python scripts/check_coverage.py target/coverage.json
```

Clean generated compiler output with `cargo clean` (preserve projects, fixtures, sources and lockfiles). There is no published native executable yet. See [design](docs/design.md), [testing](docs/testing.md), [architecture](docs/adr/0001-engine-first.md), [format](docs/format.md) and [research provenance](docs/research.md).

Code MIT. Original bundled artwork is intended to be CC0; no character art has been distributed yet. User-created work remains the user's.

See the [original inner eyelid pigmentation study](docs/medial-lid-pigment.md) and [fifth coiled crop hairstyle](docs/coiled-crop.md) and [sixth rounded bob hairstyle](docs/rounded-bob.md). [Expression starting points](docs/expression-presets.md) edit smile, jaw and eyelid controls as one action. The [read-only rig dimensions](docs/rig-dimensions.md) report rest-joint lengths in millimetres (F2 on desktop).

## Performance measurements

See [reproducible geometry and export benchmarks](docs/benchmarks.md).
