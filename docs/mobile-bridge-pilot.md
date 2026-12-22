# Native mobile editing bridge

A dependency-free C ABI wraps the same Rust editor, canonical snapshot codec
and geometry/GLB exporter as the browser and desktop. The only Rust workspace
dependencies are the two first-party crates, engine and geometry. Swift uses
a standard Clang module; Kotlin uses a small C JNI shim and serialized wrapper
with explicit lifecycle. There is no additional FFI generator, third-party
JNI crate, network service or platform-specific model logic.

The ABI owns opaque model and export handles. Each handle has one owner;
exported bytes remain immutable independently of subsequent edits and are
copied by the host before release. The caller uses the documented valid
pointer contract. No caller allocator crosses the ABI. Restore rejects bad
and oversized input before replacing the model; successful restore resets the
undo history. Domain validation and bounded history are unchanged.

## Reproducible host smoke

On Linux with Rust 1.100.1, Swift 6.4.4, Kotlin 2.5.0, JDK 27 and C compiler
available, set JAVA_HOME to the JDK and run:

```sh
cargo test --manifest-path mobile/bridge/Cargo.toml --locked
mobile/bridge/scripts/host-smoke.sh both
```

The individual `swift` or `kotlin` mode runs only that host wrapper. All
12 morph, 4 appearance and 19 pose indices are tested against the engine.
Malformed/null/oversized inputs and stale-history prevention are covered;
the lifetime test exports bytes, edits and frees the model, then reads the
independent blob. Unit tests are collected using `llvm-cov --lib --branch`
to avoid mixing duplicate unmangled symbols from static/shared/integration
objects (the exported functions are identical in the shipping library).
Measured native ABI coverage: 90/90 production lines and 22/22 branch outcomes.
The independent host integration runs actual Swift and Kotlin/JNI through a
real compiled Rust library, including edits, undo, redo, invalid imports and
exact snapshot restoration. Both produce byte-identical canonical snapshots,
static GLBs and skinned GLBs for the same commands. The posed pair passes
independent skin reconstruction (24,075 vertices, position error below
0.14 micrometres) and Khronos validation (zero errors and warnings).

The release Linux ARM64 shared object measures approximately 743 KiB; the
26 MiB static archive includes compiler/runtime link objects, not the linked
application size. Native host Swift/Kotlin and Rust tests are not iOS/Android
UI, rendering, file-provider, packaging or physical device evidence. Actual
Metal and Android viewport integration remain future work. No SDK install,
mobile signing or publishing was performed.
