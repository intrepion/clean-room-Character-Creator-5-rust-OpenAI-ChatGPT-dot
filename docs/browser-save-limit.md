# Shared browser project size limit

The new 101-byte V12 project format encodes to 136 Base64
characters. The browser's separately maintained restoration
whitelist still ended at 132, so a valid local garment-color
save reopened as the default character. The application did
preserve the original stored snapshot and refused to overwrite
it, but the user could not continue editing that save.

The actual V12 browser test now reproduces this failure and
checks a complete save/reload/edit/save/reload cycle, including
canonical downgrade to the exact original V1 bytes after both
colors are cleared. The failing version reported top color 0
instead of saved 4. With the correction the test passes.

The Rust browser model exposes the same canonical maximum
project size used by the engine and native storage layer.
JavaScript uses that bound for the file import and encoded
local-storage length before reading/decoding. The Rust canonical
decoder remains the authority for accepted versions, checksums,
field ranges and minimum encodings. There is no duplicate list
of version sizes to forget on future changes. The fixed
model coverage is 92/92 lines and 8/8 branch outcomes.

Both complete real browser hosting-path suites passed (31 each,
62 total), including valid/corrupt imports, conflict protection,
offline reload and the V12 save/reopen/save regression. All 72
prior browser project/GLB export files remain byte-identical.
Release Wasm is 2,645,323 bytes versus 2,644,932 (+391 bytes).
Native/mobile code paths are unchanged.
