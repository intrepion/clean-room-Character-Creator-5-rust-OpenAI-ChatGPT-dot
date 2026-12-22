# Original six-joint skinned GLB pilot

The shared editor now uses linear blend skinning over an original six-joint
hierarchy: root, head, left/right shoulder and left/right elbow. Bind pivots
are adjusted to the morphed anatomy. The authoring model remains deterministic
and retains the compatible v1/v2 project format. Static GLB still exports
the posed mesh; **rigged GLB** exports the neutral bind geometry with
JOINTS_0, WEIGHTS_0, inverse bind matrices, local joint rotations, and a
glTF skin hierarchy. There is no runtime dependency added.

![Neutral and skinned pose from the exported static mesh](evidence/skinned-pose-pilot.png)

All mesh parts share the same skinning transform, including clothing
anchors, eyes and hair. Zero-weight lanes are canonicalized to joint zero.
The independent JS GLB consumer reconstructs the posed geometry directly
from the exported nodes, JOINTS_0, WEIGHTS_0 and inverse bind matrices, and
compares all 20,670 vertices and normals, indices and UVs to static export.
The measured maximum posed position error was 0.000000179 m. Both independent
neutral/posed GLB pairs and an actual browser-downloaded rigged file passed
Khronos GLB validation with zero errors/warnings. The neutral and posed
rigged files are about 1.64 MB, 39,304 triangles; static files about 1.14 MB.

Use the browser's Export rigged GLB button, or native F7 / RIGGED GLB to
write a sibling `name.rigged.glb` without overwriting an existing file.
The CLI example is:

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_rigged -- person.formwright person.rigged.glb
```

This is a limited, genuinely skinned hierarchy, not a production human rig.
The lower body and individual fingers are not yet articulated, weights are
procedural and do not eliminate all self-intersections or volume loss.
No IK, animation, physical skin simulation or Blender integration is claimed.
