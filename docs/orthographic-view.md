# Orthographic inspection

Use the desktop **PERSP / O** button or O key to toggle orthographic
projection. The browser exposes an **Orthographic** toggle with a
pressed state. Parallel projection removes distance-dependent
foreshortening, making silhouette and proportion comparisons easier.
Perspective remains the default.

Orbit, zoom, and all six framing presets continue to work, and selecting
another frame preserves the chosen projection. This is purely view
state: no change to project bytes, save format, undo history, model
buffers, GLB exports, or dependencies. The camera uniform uses one
previously reserved slot; the 48-byte packet and single scene draw
remain unchanged. Orthographic zoom scales the view without moving
the fixed depth interval through the character.

The shared WGSL test renders equal-size marker quads at different
depths. The near marker is more than 1.5 times the far marker's pixel
area in perspective, while parallel projection makes their areas
match within 10%. A second pair overlaps on the optical axis and
the near red marker hides the farther green marker even when the
farther marker is submitted last. Switching back to perspective
restores the exact original pixels. The existing character render,
orbit, resize and region tests still pass.

The tests first failed because the orthographic camera field did
not exist. A live native screenshot then revealed that the cached
overlay label had not refreshed even though the scene projection
had changed. The cache key now includes projection state. The
actual native smoke checks both viewport and panel pixels, ensuring
the indicator changes and exactly restores with perspective.

Both Chromium hosting paths passed all 60 tests. All 66 prior
project and GLB evidence files are byte-identical (50 GLBs inherit
their independent validator results). Geometry and save bytes
are unchanged. The generated Wasm increases from 2,642,181 to
2,642,816 bytes (+635); gzip rises from 929,627 to 929,915 bytes
(+288). Renderer library coverage 120/120 lines and 32/32 branch
outcomes; GPU adapter 184/184 and 12/12. Desktop session 177/177
and 14/14, panel 502/502 and 90/90. No physical GPU performance
claim; mobile projection support is described below.

![Actual native perspective and orthographic views](evidence/projections.png)

The exact final desktop panel and keyboard workflows both pass,
including the visible projection indicator, exact perspective return,
save/reopen and export. All 20 prior native project and GLB artifacts
are byte-identical. Eight prior perspective viewport frames per mode
remain pixel-exact. Formatting and Clippy pass.

## Mobile projection adapters

The Swift and Kotlin studio sessions now support the same projection
toggle and preserved framing selection. The compact perspective/ortho
control in the native UI sources shares the value/precision row (the
value retains half its width). Metal and GLES use the same parallel
projection and fixed depth interval; GLES converts depth to its
native clip convention. The 48-byte camera and render packet formats
are unchanged.

Both actual host sessions pass the projection state, framing, exact
reset, project/export and preview tests. Four new body/left-foot
uniform packets exactly match raw-wgpu desktop calculations. The
isolated software GLES render changes 7,068 body pixels and 25,381
left-foot pixels and restores perspective exactly using the same
vertex buffers. All 106 prior host artifacts and 37 GLES frames
remain byte-identical. The Rust camera comparison example passes
Clippy and formatting; Swift app source parses. Physical Android/iOS
layout, Metal SDK compilation, and device launch are not yet verified.

![Actual software GLES perspective and orthographic views](evidence/mobile-projections.png)
