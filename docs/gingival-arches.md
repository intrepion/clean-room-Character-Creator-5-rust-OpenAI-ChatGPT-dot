# Recessed original gingival arches

The earlier oral pilot has individual tooth crowns, a tongue, and a
dark mouth lining. It now adds two shallow curved gum arches behind
the crowns, one for each jaw, combined into one distinct material.
The arches follow the authored mouth line and positive-opening
clearance; their depth is sampled against the actual uncut skin.
The normals are transformed through the arch shear so the new
surface lights coherently with the existing lips and teeth.

No project-format changes, dependencies, imported assets, or new
settings. Closed and pressed mouths have no gingival geometry. The
new open-mouth primitive uses 174 vertices and 320 triangles, with
a muted pink material and the shared head transform. It is a
stylized gingival backing, not a full periodontal or articulated
jaw model.

The new regression initially failed because the gum primitive did
not exist. The final tests verify two separate closed rows, topology,
unit normals, posed attachment, recessed vertices under extreme
proportions, and rays through the central incisor gap at a wide
opening. The gums are ahead of the mouth lining and behind the
original outer skin. The 41 eye/oral tests passed. The exported
open-mouth fixture preserves every existing primitive's buffer
byte-for-byte and adds only Gingiva; the prior closed-mouth native
GLB is byte-identical. Independent static and rigged GLB validation
reported zero errors and warnings, with skin reconstruction matching
within 0.20 micrometres.

A software close-up compared the same saved character at three
angles before and after: the gum adds subtle visible backing near
the dental roots and corners without masking the enamel. This
does not claim photorealism, a complete dentition model or physical
device acceptance. Full integrated client verification follows.

The final optimized implementation passed all 152 measured geometry
tests and Clippy. The scene coverage floor increased to 1740/1740
lines and 160/160 branch outcomes; all other authored geometry files
remain at their previous 100% measured floors.

Three alternating release batches on Omarchy ARM64 used the existing
deterministic `benchmark_scene --jaw` workload (120 samples per
operation, ten warmups, no instrumentation). The initial arch added
10,224 bytes to static and 14,704 bytes to skinned open-mouth
exports, with a 3.73% half-open and 5.45% fully open median scene
cost versus the preceding dental model. The closed model's
fingerprint, geometry counts and export lengths were unchanged.

To reduce the extra sampling work, each arch now retains only
triangles whose conservative sampler bounds overlap its complete
vertical range. Triangle order and the exact vertex sampler remain
unchanged. The optimized version produced byte-identical static
and rigged GLBs to the initial arch implementation. In a second
alternating comparison, scene medians decreased from 4.496 to 4.393 ms
for half-open (2.28%) and from 4.723 to 4.572 ms for open (3.20%).
The static and rigged export operation medians decreased by 1.57–2.34%
on those two fixtures. Closed-mouth timings varied by less than 1%.
This is local CPU timing, not measured GPU frame latency; the added
geometry still represents a small cost, and the two benchmark
batches should not be combined into a claim of statistical significance.
