# Independent original hairstyle and color

The same original sculpted hair meshes now support independent dark,
brown, auburn, blond and silver pigment choices. Style default retains
exact prior colors and file bytes. Choose a color without changing the
scalp, silhouette or UV atlas, and change style without losing a selected
override. Eyebrow pigment follows the chosen hair color. No new topology,
textures, renderer dependencies or proprietary assets.

![Original short style with blond override](evidence/hair-color-blond.png)
![Original swept style with the same blond override](evidence/hair-color-swept.png)

Desktop: the COLOR button next to the hair-style button (or C) cycles
through choices. Browser: select the hair style and independent hair color.
The native mobile source includes the fifth appearance field; device SDK
verification is pending. The headless editor accepts `set-appearance FILE
hair-color VALUE`; v8 replay supports the same field. The first four
appearance IDs retain their meanings.

A non-default override uses a canonical 93-byte v8 project. Clearing it
returns the exact appropriate previous project bytes, including v7 smile.
Undo/redo restores the override and the style independently. Test-first
checks verify noncanonical zero override, out-of-range palette byte and
wrong magic are rejected even with a valid checksum. Geometry tests verify
all five recolors preserve exact hair positions, normals, UVs and indices;
style changes preserve the override. All core tests and additive floors
pass: engine 305/305 lines and 70/70 branch outcomes, CLI 101/101 and 38/38,
hair 126/126 and 8/8, desktop panel 383/383 and 56/56. Native mobile ABI and
browser bridge floors are unchanged.

Both exact browser routes pass all 21 tests, including the actual color
change, style change, v8 save/reload, legacy reset, and protected v8 import
confirmation. All 36 previous browser project/GLB files compare byte-for-byte
and all 34 final browser GLBs validate with zero errors or warnings. The
native desktop panel test confirms actual palette pixels, 93-byte save and
exact legacy undo/reset. Both native-language hosts produced identical v8
project and static/skinned GLB and preview bytes; 37 older artifacts remain
exact. The mobile preview independently matches the static GLB, software
GLES draws changed hair and returns exactly after orbit, and the colored
GLBs pass validator 0/0. Independent static/skinned reconstruction of 24,327
vertices matches within 0.087 micrometres; native/browser static positions
match within 0.12 micrometres with exact topology and material colors.

Both actual native keyboard and panel smoke passed; exact desktop mobile preview
matched all 24,327 vertices and 137,946 indices. Offscreen wgpu and Clippy
passed. The reproducible release CPU benchmark on unchanged default-color
fixtures: neutral scene 3.977 → 3.991 ms (+0.3%); common scene 5.200 → 5.271 ms (+1.4%). [Raw results](evidence/hair-color-benchmark/).
