# Render-ready native viewport packet

The Swift and Kotlin adapters now expose an immutable, versioned packet
from the shared posed character scene. It contains the same 36-byte
position/normal/linear-RGB vertices and u32 rebased indices consumed by the
desktop renderer. A 16-byte little-endian header identifies the format and
counts. The native wrappers reject truncated, invalid and oversized packets;
the packet remains valid after subsequent model edits or destruction. Native
views can retain a single upload while turning the camera; rebuilding happens
only for a changed model. No new external dependency or GPU backend enters
the mobile bridge.

Test-first: missing export kind 3 initially failed; all five bridge tests
now pass, including malformed geometry, limits, pose/export equality, changes,
undo and ownership. Rust coverage: ABI 91/91 lines and 22/22 branch outcomes;
preview packer 56/56 lines and 24/24 branch outcomes. Rust Clippy passes.
Actual Swift/Kotlin/JNI host smoke exports byte-identical packets from the same
posed character (24,075 vertices, 136,578 indices, 1,413,028 bytes).
Independent Node GLB comparison verifies exact position, normal, material
color multipliers and rebased triangle indices, including rejection of a
deliberately corrupted vertex. The existing production desktop packer matches
the same packet byte for byte using the canonical saved project.

Run:
```sh
mobile/bridge/scripts/host-smoke.sh both
# Substitute the printed evidence directory.
node mobile/bridge/scripts/compare-preview.mjs "$out/swift.preview" "$out/swift.glb"
cargo run --manifest-path graphics/render/Cargo.toml --locked --example compare_preview -- "$out/swift.formwright" "$out/swift.preview"
cargo run --manifest-path mobile/bridge/Cargo.toml --locked --release --example benchmark_preview
```

Three serial release runs, each with 120 measured samples after 10 warmups
per workload, on Omarchy ARM64. Median of per-run medians: 8.096 ms for
preview rebuild/packing vs 8.107 ms for static GLB generation, approximately
the same CPU cost. Median p95 8.231 vs 8.226 ms. Packet generation saves the
host from GLB parsing but is not a frame-time measurement; a camera-only
redraw requires no new packet. [Raw measurements](evidence/mobile-preview-benchmark/).
No physical mobile GPU or SDK build was performed.
