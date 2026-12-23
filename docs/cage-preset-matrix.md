# Combined original body/face cage inspection

Inspect all sixteen body × face starting shape combinations independently,
rather than treating a single neutral pose as representative. The developer
example only writes into a new directory (it refuses an existing directory).

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --example export_cage_matrix -- /path/to/new-matrix
python3 graphics/validation/cage_crossings.py /path/to/new-matrix/*.glb
node graphics/validation/validate.mjs /path/to/new-matrix/*.glb
```

All sixteen exact exported shapes have distinct POSITION data, identical
11,576-vertex and 22,980-triangle counts, and exactly equal index and UV
arrays. The independent [strict crossing report](evidence/cage-preset-matrix.json)
returns zero pairs for every combination after the finger and toe clearance
adjustments. All sixteen pass independent Khronos GLB validation with zero
errors and warnings. The four synthetic detector tests and strict Clippy
for the export example pass.

The test covers the original *rest cage*, not arbitrary joint poses,
clothing overlap, adjacent-vertex/coplanar/edge contacts, or Blender
import. It does not certify a collision-free or manufacturable character.
No runtime dependency, editor behavior, or existing CI gate changes.
