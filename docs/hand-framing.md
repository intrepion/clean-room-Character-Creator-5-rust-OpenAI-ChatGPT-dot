# Focused hand inspection

Choose **L HND** or **R HND** in the native editor (J/K keyboard
shortcuts), or **Left hand / Right hand** in the browser. The existing
Body and Face options remain available. The view centers on the selected
knuckle ring, then the usual zoom and orbit controls work around that
point. Pose, arm length and height changes update the center, including
when the displayed character is a reference rather than the working
model. Some extreme poses can occlude a hand; orbit to inspect it from
the other side. This is an original stylized anatomy pilot.

![Left and right native hand inspection](evidence/hand-view-native.png)

The camera evaluates the existing wrist hierarchy along with shoulder,
height and arm-length shape. It does not regenerate or upload geometry.
The raw wgpu camera uniform grows from 32 to 48 bytes; the original
vertex/index data, draw count and dependency count remain unchanged.
The new framing selection is transient: no project format change,
dirty flag, undo entry or GLB change. The subsequent mobile extension is described below.

Test-first coverage checks camera validity, both off-axis centers,
both selected panel highlights, comparison framing and the posed nail
vertices being within 14 cm of the selected hand center. The software
offscreen render verifies central skin pixels on both hands and exact
body pixels after reset. Both actual Chromium hosting paths pass 26
tests each, and all 60 prior project/GLB artifacts remain byte-identical.
The native panel workflow and original viewport screenshots also pass;
original front, face, body-reset and pose-undo pixels are identical.
Geometry pose coverage 298/298 lines, 48/48 reported branch outcomes;
desktop session 165/165 and 12/12, panel 478/478 and 78/78;
renderer core 117/117 and 32/32, GPU adapter 184/184 and 12/12.

The release browser WASM grew by 577 bytes (2,636,549 → 2,637,126
bytes); deterministic gzip grew by 450 bytes (926,680 → 927,130).
No dependency or project format changed.

Both actual native workflows (panel and keyboard) passed, including
save/reopen and static/rigged export; all 20 previous native project/GLB
artifacts are byte-identical. Offscreen wgpu and Clippy also passed.

The shared hand target alone takes a median 78 ns/call (neutral) and
176 ns/call (posed), across three serial uninstrumented release runs,
each with five 100,000-call batches after warmup. Reproduce with
`cargo run --release --locked --manifest-path graphics/Cargo.toml --example benchmark_hand_target`.
This measures only CPU camera target evaluation, not GPU/frame time.

## Swift/Metal and Kotlin/GLES client extension

The native mobile sources now expose the same four camera choices,
with short labels and accessible full names. The precision toggle moved
next to the current field value; the number of control rows is unchanged.
The existing C ABI gains a read-only hand target returning three floats
by value (side 0 left, 1 right; invalid side or null handle returns NaNs).
Swift and Kotlin use the same target and 48-byte uniform layout as raw
wgpu. Camera changes do not refresh the preview packet or add history.

![Software GLES host: left, right and bent elbow hand inspection](evidence/hand-framing-gles.png)

Both actual language host integration tests passed: neutral left and right
and extended-arm/bent-elbow camera packets were byte-identical to each
other and to the six matching desktop camera calculations. Preview
packets match the desktop packer exactly (24,666 vertices / 137,232
indices). Host tests verify reference comparison, orbit around the hand,
and exact body reset without save or export changes. All 69 prior mobile
project/GLB/preview artifacts and 17 previous GLES images are byte-identical.
The four new static/rigged GLBs validate independently with zero errors or
warnings; skin reconstruction agrees to 0.151 micrometres.

The actual software GLES test used the exported Kotlin camera values and
the production Android shaders with unchanged vertex buffers. It checks
both sides produce different pixels, the bent-elbow hand remains visible,
Z offset affects the frame, and reset restores exact body pixels. The
new images above are **software host renders**, not screenshots from an
Android device. Swift app sources parse; building and running the actual
Metal/iOS and Android applications requires their SDKs and device/simulator
verification, which are not claimed here.

Rust mobile ABI coverage is 127/127 lines, 32/32 reported branch outcomes;
preview 56/56 and 24/24, Clippy and formatting pass. No project or preview
schema change and no new dependency. The uninstrumented Linux ARM64
shared Rust library increased 264 bytes (787,320 → 787,584); this is not
an APK or iOS app size measurement.
