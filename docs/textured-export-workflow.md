# Optional one-command original textured GLB export

This offline development tool runs the original, independently verified paint atlas, skin bake, material and texture packing stages from one saved Formwright project. It is not yet integrated into the editor viewport and does not claim realistic skin or Blender import verification.

Use the Rust toolchain specified in the repository, Python 3 with NumPy and Pillow (the existing diagnostics were verified with Python 3.14.10, NumPy 2.5.5 and Pillow 13.0.0 on Omarchy), and Node with the existing locked Khronos validator dependencies:

```sh
npm ci --ignore-scripts --prefix graphics/validation
python3 graphics/validation/export_textured_character.py person.formwright person.glb --kind rigged --finish roughness --compact
```

Choose `--kind static` for an **unposed** static character, `--kind rigged` (default) to retain the authored skeleton and pose, or `--kind expression` for the rig with three editable eyelid targets. `--finish base` (default) embeds the original pigment bake; `--finish roughness` adds an original linear roughness map; `--finish pigment` applies subtle fine pigment variation. Choose `--finish combined` to embed both original pigment variation and the canonical linear roughness map in the same GLB. `--compact` tries lossless PNG packing and retains the original when no smaller file is possible. No new runtime dependency is added.

The exporter reads the project once into a disposable snapshot and works in an isolated temporary directory on the same volume as the output. Every stage verifies geometry and corresponding material data, and the final file passes the independent Khronos validator before publication. Static direct atlas transfer of a posed character is refused rather than silently discarding the pose. The rigged and expression workflows compare the reconstructed pose and expression behavior against the original export.

Output must be a new `.glb` path in an existing directory on a local filesystem with hard-link support. The exporter does not replace an existing file or a concurrently created file; it leaves no partial output after errors. The source project is never rewritten. The JSON receipt contains the project and result SHA-256, byte count, kind, finish, and whether compaction actually reduced the size; diagnostic logs go to stderr. Unlike editing and exporting in the normal app, this optional texture generation is offline, CPU-intensive development tooling.

## Verification on Omarchy ARM64

Seven transaction tests cover successful publication, existing and racing outputs, failures and temporary cleanup, escaping the owned scratch directory, missing output parent/extension, and broken symlinks. All 50 current Python diagnostic tests pass. The transaction tests use only the Python standard library and run in the existing Linux GLB validation job.

Real CLI tests used paths with spaces and an authored, posed character with non-neutral jaw, thigh, eyelid, skin, elbow, shoulder, knee and head controls. The three validated outputs were unposed static/base (1,619,976 bytes after exact packing), posed rig/roughness (2,489,112 bytes after exact packing), and posed expression/pigment (2,628,820 bytes; already no net packing savings). All three pass the independent Khronos validator without errors or warnings. The rig and expression outputs match the earlier manual pipeline byte-for-byte. A posed static request and an existing output were refused without writing partial results or changing either input project's SHA-256. This tests the offline tool, not live textured editing or Blender import.


## Combined original skin textures

The optional combined finish first validates the original pigment field and the pigmented base-color PNG. It then preserves the verified pigment and all earlier binary data when appending the original roughness map. The glTF material uses a roughness factor of 1, zero metallic factor, and the linear green channel of the metallic-roughness map on the same paint coordinates, separately from the sRGB pigment image. The original geometry, rig, expression targets and project bytes are unchanged. If either stage fails, no partially textured export is published.

The three real combined exports (lossless compact option) measure 2,150,800 bytes static, 2,791,844 bytes rigged, and 2,856,928 bytes expression. All ten real GLBs independently validated with zero errors/warnings. For each kind the combined decoded pigment/roughness pixels matched those from the two standalone finishes exactly; all 66/95/179 accessors and both material bindings matched. The earlier static/base, rigged/roughness and expression/pigment files remain byte-identical. The two input projects' SHA-256 hashes are unchanged. All 53 Python diagnostic tests pass, including three new publication/failure/combined verification order tests. No new runtime dependencies or claims of Blender import or physical GPU rendering.

To independently compare the three combined and six separate files, use the same input project for each kind and export as `static-pigment.glb`, `static-roughness.glb`, `static-combined.glb` (and analogous `rigged-*` / `expression-*` files). Then:

```sh
python3 graphics/validation/verify_combined_texture.py path/to/exports
```
