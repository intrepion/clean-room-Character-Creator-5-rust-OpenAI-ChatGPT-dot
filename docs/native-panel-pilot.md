# Native graphical editing panel

This is the first graphical control surface for the original standing character.
It renders through raw wgpu, using no new product dependencies. All 12 shape
parameters have visible current values and −/+ buttons. The selected shape is
highlighted. Skin and eye palette cycling, undo and redo, zoom, save and GLB
export have clickable controls, with keyboard equivalents and onscreen project
status. F5/F6 still use explicit project/export paths; the prior dirty-close and
no-overwrite safeguards still apply. Hair, clothing and further anatomy work are
not falsely represented as finished controls.

The layout is shared by input hit testing and rendering and scales to the
window. A 5×7 bitmap alphabet is authored in source. One opaque overlay pass
uses a fixed-capacity reusable vertex buffer; all panel rectangles/glyphs are
submitted in a single draw. The panel vertex stream is regenerated only when
the size, model, dirty state, selection or visible status actually changes;
orbiting alone does not rebuild or upload it. The scene renders into the
available left viewport at its true aspect ratio, not under the overlay.
No measured hardware performance improvement is claimed. Screen reader
integration, full focus traversal, touch support and polished visual design
are future work; keyboard shortcuts are not equivalent to OS accessibility.

## Verification

Software GLES on Omarchy ARM64, through an isolated Sway compositor:
click and keyboard editing, undo/redo, zoom, orbit, resizing, save, export,
reopen, exact GLB bytes, and dirty-close guard. A test-only C client uses the
virtual pointer protocol from the pinned existing Wayland dependency, generating
bindings in the temporary test directory; it refuses non-test compositor
names. No pointer input targets the user's active desktop. The screenshot is a
real captured window from this nested test, not an artist mockup.

![Graphical panel after height and skin edits](evidence/native-panel-pilot.png)

Run on Linux with existing sway, grim, wtype, Python/Pillow, Mesa GLES; the
pointer mode additionally needs a C compiler, pkg-config, wayland-client
development files and wayland-scanner. The default Wayland protocol XML is the
existing locked wayland-protocols-wlr 0.3.12 Cargo source. Override with
FORMWRIGHT_WLR_PROTOCOL_XML when using another path to that exact XML.

```sh
cargo build --manifest-path desktop/raw/Cargo.toml --locked
desktop/raw/scripts/wayland-smoke.sh desktop/raw/target/debug/formwright-desktop panel
desktop/raw/scripts/wayland-smoke.sh desktop/raw/target/debug/formwright-desktop keyboard
```

Three panel tests started with a missing-module failure, followed by the real
implementation. Tests cover every shape control, palette/action hits, empty and
boundary points, multiple sizes, bounded vertices, displayed state changes,
the glyph alphabet and status truncation. 230/230 measured source lines and
28/28 branch outcomes in panel.rs; session remains 96/98 and 6/6. The platform
adapter remains outside source coverage and is separately exercised through the
real window; no claim of whole-app 100%. Existing renderer coverage test gained
a partial viewport pixel check including out-of-bounds requests and the
model-center test. Raw renderer 254/254 lines and 38/38 branch outcomes,
including actual offscreen software GPU test. Per-file gates retain the prior
session and renderer requirements and include the new source with its full
measured coverage.

The model remains a rough anatomical pilot. The primary milestone cannot be
accepted solely on the strength of these controls; it requires believable
original anatomy, hair and fitted clothing, independent GLB inspection and
cross-client interaction verification.
