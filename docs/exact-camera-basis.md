# Exact cardinal camera basis

The shared Rust renderer used floating-point trigonometry even for the
four exact inspection angles. The mobile sessions intentionally use
canonical sine/cosine pairs to eliminate platform-specific near-zero
rounding. A test-first regression found a nonzero cosine for the left
profile's exact right angle. The shared desktop/browser renderer now
uses the same four pairs for exact cardinal angles (including negative
angles from free orbit), with no snap tolerance: the adjacent
representable free-orbit angle still uses its actual trigonometric
rotation. Projection, zoom, target and other camera fields stay exact.

Four independent 48-byte camera packet fixtures in
`graphics/render/tests/fixtures/mobile-angle-*.camera` were exported by
actual Swift and Kotlin host sessions for a neutral face at 384×384,
0.95 distance, orthographic. They were byte-identical across the two
hosts. Rust now matches all four complete packets byte-for-byte.
There is no change to character geometry, history, file format, vertex
buffers, shader or number of draw calls, nor a new runtime dependency.

All renderer tests including ignored software-GLES pixel checks pass.
Renderer production coverage is 126/126 measured lines, 38/38 reported
branches; GPU adapter remains 184/184 lines and 12/12 branches.
The coverage floor rises to match. Strict Clippy also passes after
using the equivalent fixed-chunk iterator in an existing pixel test.

The uncompressed optimized browser WASM grew by 137 bytes (2,659,024
→ 2,659,161); dependencies are unchanged. Camera-only performance
measurement must be run serially without concurrent builds or tests.

Direct browser suites passed 39 tests each at the root and subpath;
all 110 previous project and GLB artifacts were byte-identical. With the
inherited transactional storage change, 44 tests passed at each hosting
path (88 total), and all 110 direct artifacts matched exactly. The first
combined run hit Chromium's Unix-socket path-length limit before it could
launch; the unchanged tests passed using a shorter temporary directory.

Both isolated native panel and keyboard smoke checks passed with
four distinct orthographic views and exact cycle/free-orbit reset.
All 32 predecessor project snapshots and 12 GLBs remain byte-identical.
The native renderer, desktop tests and strict Clippy also pass.
