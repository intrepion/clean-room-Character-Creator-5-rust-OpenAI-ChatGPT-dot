# Verified browser GPU recovery

The original software Chromium WebGPU failure was reproduced without the
studio: Google SwiftShader accepted an adapter, then a minimal JavaScript
clear and triangle plus readback lost the device. GPUBuffer.mapAsync
reported an AbortError: "A valid external Instance reference no longer
exists." An offscreen texture readiness check alone could succeed while
the actual canvas remained blank. That did not demonstrate a character
mesh bug or a successful WebGPU presentation.

The experimental browser WebGPU route now configures the real surface
with the WebGPU canvas COPY_SRC usage and validates a known clear pixel by
GPU readback, not a screenshot surrogate or adapter label. The readiness
copy is one pixel. On a rejected/incorrect readback the device is destroyed
and the candidate is abandoned. The browser bounds startup time, and on
loss or failed render it creates a **new canvas** before attempting WebGL2.
A recovering software GPU process may transiently reject a new context;
there are at most three staggered fresh-canvas attempts. Model, undo/redo,
camera and local project remain in the existing editor. A late startup
result is freed, and stale resize observers are detached. Default rendering
remains the previously verified raw-wgpu WebGL2 route. No new package was
introduced into Cargo.lock; existing js-sys is used for Promise bridging.

In an isolated Chromium profile with software graphics, two additional
tests passed at root and hosted subpath. One injected GPUBuffer.mapAsync
rejection after real WebGPU context acquisition (initially red), and
verified the replacement canvas, actual shaded model pixels, morph editing,
orbit and save. One used the unmodified experimental route and verified
actual render pixels, edit and save. It recovered using WebGL2 on both
hosting paths. The default renderer, local project, PWA installability,
offline editing/export, safe import and coherent update tests also
passed: 8 tests at each path, 16 executions. No physical-device WebGPU
rendering claim is made. A browser that passes the startup probe still
requires real visual verification on a capable GPU before WebGPU becomes
the default. The Rust model coverage is unchanged; the canvas adapter is
covered by the browser acceptance tests rather than native instrumentation.

![Actual recovered model frame from the isolated browser](evidence/browser-webgpu-fallback.png)
