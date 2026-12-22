# Product design

Approved December 22, 2026. Formwright (working name): offline-first realistic adult human creation, neutral charcoal UI, studio lighting, large interactive viewport. Start from a carefully authored, consistently indexed anatomy; adjust facial landmarks and body proportions, appearance, hair and fitted clothes, orbit and zoom, compare, undo, save, reopen, export. No proprietary branding/assets. A functioning renderer with a visibly poor mannequin fails the primary goal.

## First usable milestone acceptance

1. Fresh launch, change height, body and jaw/face proportions; two materially different adult humans with credible silhouettes and continuous geometry viewed from front and side.
2. Change skin, eyes, hair and outfit; inspect under neutral lighting; attachments and materials deform correctly.
3. Make an unwanted edit, undo, redo; exact state restored and displayed in viewport.
4. Save, close and reopen offline; model and appearance restored; failed save preserves current edits and existing disk copy.
5. Export GLB and independently inspect in Blender; shape, materials, UVs and proportions match.

The first native viewport and its graphical panel have passed isolated software-rendered interaction tests for undo/redo, save/reopen, and unchanged GLB content after reopening. Shape and skin controls have live visual evidence. The realistic anatomy, attachment/material deformation, independent Blender import and physical-platform acceptance remain open. This is not the finished first milestone.

## Incremental delivery

1. Root engine/storage/headless: bounded commands, undo, snapshot and replay (first PR).
2. Original anatomy and vertex morphs, geometry validation, UV layout and GLB export; inspect in independent renderer/Blender. Track provenance. No placeholder silhouette as final acceptance.
3. Shared raw wgpu graphics (scene and shaders), one winit desktop app (all custom UI drawn directly with wgpu), input and file workflow.
4. Astro + TypeScript accessible web controls, Rust/Wasm shared engine and renderer, tested WebGPU/WebGL2 fallback, installable PWA and offline data handling. Main-only tested Pages deployment after checks.
5. Detailed skin, fitted clothes, rigging, posing and expressions; native Android Kotlin and iOS Swift bridges; optional Axum + ConnectRPC + SQLite service after offline editor is useful. Rigged GLB export; FBX when justified.

Independent graphics, desktop/raw, web, mobile/bridge, server, and research workspaces will be added when they contain real implementation. Each has locked dependencies and applicable CI, security and coverage. Mobile lifecycle/file picking/accessibility remain native. Establish measured performance budgets and repeatable fixtures before optimization; no benchmark numbers yet.
