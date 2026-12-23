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
dirty flag, undo entry or GLB change. Native mobile clients retain the
existing body/face views in this revision.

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
