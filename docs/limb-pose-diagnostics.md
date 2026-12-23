# Combined limb pose diagnostics

A repeatable exported-mesh fixture distinguishes known shoulder folds from
elbow, knee and hip regressions. This change adds diagnostics only: the
production rig, topology, geometry, save format and rendering are unchanged.

The example writes 36 original projects and matching baked/static and rigged
GLBs. For each of the three original outfits it includes left/right shoulder
raises of 45/75 degrees with a 60-degree elbow bend; it also includes left/right
30-degree hip flexion and 60/95-degree knee bend at neutral and +300 height.

```sh
cargo run --locked --release --manifest-path graphics/Cargo.toml \
  --example export_limb_pose_probe -- /path/to/new-fixtures
find /path/to/new-fixtures -maxdepth 1 -name '*.glb' ! -name '*-rigged.glb' -print0 \
  | sort -z | xargs -0 python3 graphics/validation/posed_skin_crossings.py
```

The independent report selects only the skin primitive of an original baked
character. It refuses a rigged model or unevaluated morph targets. It uses the
existing development-only strict interior crossing detector, not runtime
collision detection. Shared-vertex, coplanar, near-boundary and touching
triangle contacts are excluded; outfit, hair, other primitives and arbitrary
poses are outside this measurement. The report's triangle indices are local to
the skin primitive.

The baseline [36-file report](evidence/limb-pose-baseline.jsonl) finds zero
strict pairs in the 24 lower-limb samples and 162 in the 12 shoulder samples
across all outfits (sum over fixtures, not unique defects). The new Rust
regression checks preserve the measured region-specific ceilings for the
existing shoulder poses, including body presets, width/height/girth endpoints
and four intermediate diagonal body shapes. These ceilings are **not** a
collision-free or realism acceptance criterion; the goal remains to reduce
these counts without damaging other shapes.

A wider, slanted shoulder weight field experimentally cleared all 36 exported
samples and substantially reduced crossings in several shape presets. However,
closer sampling of intermediate narrow body shapes revealed regressions in
some raised-arm cases. For example, the last tapered candidate changed the
right 75-degree shoulder fixture at width/height -300 from 19 to 24 strict
pairs. The improvement is not included in this change. Future work should
address shoulder blending/geometry as a continuous deformation problem rather
than tune only a few discrete poses.

The report also has synthetic unit fixtures for both supported index formats
and rejection of rigged, rest-cage, unbaked and inconsistent accessor layouts.
No dependencies or existing coverage gates change.
