# Testing and evidence

First PR: intentional red tests for engine (3), storage (3), CLI (2) against empty implementations, followed by passing behavior. Local Omarchy aarch64 stable Rust 1.100.1: locked tests, formatting, Clippy warnings denied, wasm32 engine compile, exact replay, dependency and coverage-gate self-tests. Hosted evidence pending until exact head is green. No GUI, visual parity, renderer benchmark, device run or GLB acceptance claimed.

Branch coverage measured on Omarchy with nightly 2026-12-18 and cargo-llvm-cov v0.9.4. Denominators are instrumented source lines and reported branch outcomes, not all paths.

| Production file | Lines | Branch outcomes |
|---|---:|---:|
| engine/src/lib.rs | 116/116 | 18/18 |
| storage/src/lib.rs | 71/73 | 10/12 |
| headless/src/main.rs | 65/65 | 14/14 |

No production files excluded. Uncovered storage paths concern external non-cooperating writers racing atomic create and underlying I/O failures during publication/staging. Later isolate injectable file operations and test failure recovery. Floors use observed fractions per file, reject missing records, and require updating inventory when adding files. CI retains JSON. Coverage tool is separate from shipped dependencies; its upstream locked serde version is yanked, tool-only and not shipped; revisit at next upstream release. Root code has zero external packages; CI rejects accidental additions pending audit/license-policy integration.

Future PRs add property, fuzz, mutation, graphics visual regression, accessibility, performance regression, persistence recovery and real web/desktop interactions as functionality lands. First milestone is not accepted until actual UI and exported asset have been independently exercised.
