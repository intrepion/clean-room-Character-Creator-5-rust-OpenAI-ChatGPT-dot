# Read-only rest rig dimensions

The working character has four measurements in rounded millimetres:
left-to-right shoulder and hip **joint** breadth, shoulder–elbow–wrist
chain length, and hip–knee–ankle chain length. These are computed from the
same authored unposed joint centres used by the rig and inverse-bind
matrices, not skin surface measurements, actual height, clothing sizes or
the bounding box of a posed character.

The web editor displays all four under **Rest rig dimensions**. On
desktop, press **F2** to display `RIG MM S… H… A… L…` in the status line
and window title. The native iOS and Android source adds an on-demand
**Rig sizes** dialog. These values describe the working character even
when a reference is displayed. Changing pose or hair does not alter
them; editing relevant shape fields does. Querying them does not alter
project bytes, undo history, dirty state, geometry or exported files.

The shared implementation needs only the bounded rest pivots already
used for rigging, not an extra mesh generation/download or dependency.
The neutral rig yields shoulder 348 mm, hip 172 mm, arm 422 mm and leg
816 mm. A wide-shoulder edit yields 393 mm shoulder breadth. The
test-first geometry and browser-model regressions verify independent
shape edits, pose/pigment independence and undo. The real browser
measurement test and both real native language host tests passed.

The independent GLB checker reads inverse-bind matrices by named joint,
not the working model implementation. Reproduce a report with:

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example rig_dimensions -- character.formwright
python3 graphics/validation/verify_rig_dimensions.py character.rigged.glb '[348,172,422,816]'
```

Substitute the reported values for a non-neutral character. The five
original hairstyle static and rigged release exports remain
byte-identical; the checker matched all five neutral rigs and five
actual edited/posed exports, including a 489 mm arm-chain example.
Native mobile host tests are separate from physical device/UI acceptance.

The full browser suite passed 171 tests across three hosting paths,
retaining all 171 previous GLBs and 69 project files byte-for-byte.
All 114 mobile GLBs, 61 regular project files, 32 camera packets and
43 preview packets match the previous milestone exactly. The measured
source floors are now geometry pose 408/408 lines and 56/56 branches,
browser model 118/118 lines and 8/8 branches, mobile bridge 178/178
lines and 46/46 branches, and desktop session 260/260 lines and 20/20
branches. Existing component gates are retained. Software GLES passed.
The verifier rejects an intentionally incorrect report, and another
actual proportion preset also matches the independent bind measurement.

Both isolated native desktop walkthroughs verified the real F2 report
and completed the existing full interaction and save/reopen checks.
All 26 native GLBs independently validated with no errors or warnings;
all 26 exports and 50 saved project files match the preceding build
byte-for-byte. No new project fields or desktop render inputs are used.
