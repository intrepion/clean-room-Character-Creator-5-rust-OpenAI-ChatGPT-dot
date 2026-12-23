# Browser adapter cost as character detail grows

On 2026-12-23, Omarchy ARM64 (M1), Chromium 159.0.8154.112 / Node 26.15.1, software WebGL2 (ANGLE SwiftShader), compared immutable baseline `3f0bf1a6336634771981415b5cb701739979a303` (the Pages candidate) with `69de1686e90e5ce7112ed722039717553025a9f1` (the private detail chain). Both use their own locked release WASM builds. Ten fresh browser processes per variant, alternating pair order to reduce machine drift. 800×600 canvas, neutral character, eight successive height edits (+10, +20, +30, +40, +30, +20, +10, original), draw after each edit, then one static GLB. Check exact GLB magic, final height, WebGL2 backend and one repeatable SHA-256 per variant. The exports are deliberately different between versions because the character geometry evolved.

| operation | baseline median (range), ms | detailed median (range), ms |
|---|---:|---:|
| first draw submission | 26.90 (26.1–29.4) | 44.85 (43.8–45.6) |
| eight edits and draw submissions | 44.90 (43.7–45.4) | 114.15 (111–116) |
| synchronous GLB export | 6.60 (6.4–6.7) | 14.20 (14–14.4) |
| static GLB bytes | 1,078,768 | 1,402,688 |

WASM deployment asset size: 2,537,679 → 2,667,085 bytes; JS 71,151 → 74,454 bytes. All ten GLBs per version had the same digest (raw samples in [JSON](benchmarks/browser-adapter-2026-12-23.json)). These are elapsed synchronous browser calls, not display FPS, GPU execution times, or real hardware latency. Full UI automation had similarly larger edit/export elapsed times but erratic download/reload waits (tens of ms to over a second); do not treat those as CPU costs or use those offline reload results as a speedup.

## Reproduce

Build both revisions' web/bridge release WASM and wasm-bindgen web outputs as described by the web build script. In a dedicated temporary directory, serve only a minimal page (`probe.html`, with `<meta charset="utf-8"><canvas width="800" height="600"></canvas>`) and each generated module plus its WASM file under `/baseline/` and `/latest/`. Bind a test-only local HTTP server to 127.0.0.1. From `web` after locked dependency setup, run `node scripts/benchmark-adapter.mjs http://127.0.0.1:PORT result.json`. This uses the installed Omarchy Chromium at `/usr/bin/chromium`, headless software WebGL2, and never uses a real browser profile. Stop the server on completion. The older adapter ignores the two trailing camera arguments; the latest uses body/perspective mode explicitly.

The increase is real for this workload but does not isolate individual changes. Next profile CPU-side scene generation, preparation and upload separately; retain visual/detail and exact export regression fixtures rather than discarding anatomy for speed. Do not add a timing gate from two dissimilar models. No production or release gate changes here.
