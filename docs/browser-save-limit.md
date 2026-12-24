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

## Integrated milestone four verification

A separate pre-deployment combined offline rehearsal reproduced the
same V12 restoration failure (top color 0 instead of 4), so the
shared-bound correction was included in this milestone rather than
shipping the known-bad intermediate revision. The corrected exact
candidate passed 108 real browser tests (36 per root, generic subpath
and exact Pages path); all 81 earlier GLBs and 27 earlier project
files match byte-for-byte. All 81 GLBs independently validate with
zero errors or warnings. The measured browser model remains 92/92
lines and 8/8 branch outcomes.

The combined corrected Pages-path smoke also exercised independent
hand/foot framing, reversible orthographic projection, arm length
and chest depth, and the 101-byte V12 offline save/reopen with
both garment overrides. All five smoke exports independently
validate, including two exact rig reconstructions. The final V12
project, static and rigged downloads are byte-identical after an
offline reload. No page errors or requests outside the tested site.
Hosted checks and actual deployment remain separate.
