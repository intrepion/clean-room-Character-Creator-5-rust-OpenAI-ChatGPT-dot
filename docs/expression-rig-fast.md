# Faster expression export without changing GLB bytes

The optional expression exporter now samples the existing face patches
during its original bind-scene construction. It builds only the six
additional eyelid/lash meshes for its three endpoints; the body, hair,
garments, skin aperture, accessories and other geometry are built once
rather than four times. The ordinary static and rigged export paths
still construct only the requested base mesh. The target metadata and
all emitted GLB bytes are unchanged.

An exact independent export comparison across 12 distinct browser
fixture projects (including jaw opening, body proportions, hair and
gaze) matched every GLB byte. The posed half-closed fixture and all
three independently reconstructed endpoints also remain byte-identical.
Both Swift/Kotlin host paths pass, with all 143 previous project,
GLB, camera and preview artifacts byte-identical.

Three serial alternating 120-sample release runs on Omarchy ARM64:
median of batch medians in milliseconds.

| Fixture | Before expression export | After | Change |
|---|---:|---:|---:|
| Neutral | 17.644 | 6.071 | -65.59% |
| Half-closed | 17.655 | 6.063 | -65.66% |

Median-of-p95s fell from 17.775 to 6.156 ms and from 17.749 to
6.118 ms respectively. Ordinary scene/static/rigged median timings
for the neutral/common fixtures remain within 0.67% of the
preceding implementation. This is CPU export timing, not frame rate.
The optional export is now about 1 ms slower than ordinary rigging
in these fixtures, instead of about 12 ms. No dependency added.
The geometry coverage gate measures 1466/1466 production lines and
142/142 branch outcomes. Raw timings are in the evidence folder.

Both direct Chromium hosting paths passed all 35 tests. Every one of the
96 earlier project and GLB files matches exactly. The browser expression
GLB validator reports zero errors/warnings, and the independent
zero-weight-base reconstruction matches within 0.087 µm. All existing
desktop, browser, mobile and renderer coverage floors pass; final core,
geometry, browser and mobile Clippy passed.

The combined transactional save fix and optimized expression exporter
passed 40 browser tests on each hosting path (80 total), reproducing
all 96 direct-test project and GLB bytes.

The full native panel and keyboard regressions passed, including the
expression export and re-open comparison. All 32 previous native
project and GLB artifacts remain identical across both runs.
The renderer offscreen tests, desktop tests and Clippy passed.
