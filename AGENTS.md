# Formwright contribution rules

- Implement original behavior from approved design and public functional research only. Never use Character Creator source, extracted models, materials or UI assets.
- One shared domain model, explicit ordered commands, bounded validation, canonical replay. No rendering, host I/O or networking in `crates/engine`.
- Tests first; verify intended failure, make smallest green change, refactor and run relevant checks. Never lower coverage floors without approval.
- Work from main on `codex/<issue>-<topic>`; focused issue-linked draft PRs. Merge only after authorization and exact-head checks. Use pinned actions and least privilege; no untrusted code on personal runners.
- Keep root workspace small, independent workspaces for graphics/desktop/web/bridge/server/research. Commit each lockfile and verify stable versions against upstream.
- One raw wgpu desktop UI and shared renderer, no GUI framework. Test web via HTTP server at root and Pages subpath. Never claim visual or physical-device verification from headless tests.
- Preserve saves, source, provenance and retained evidence. Cleanup generated files only. No system installs or public release outside authorized scope.
