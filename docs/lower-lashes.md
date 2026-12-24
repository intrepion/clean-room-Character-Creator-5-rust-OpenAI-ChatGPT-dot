# Original lower eyelashes

Twenty-two short, tapered, independently closed lower lash wedges follow
the lower eyelid rim, eleven per eye. The individual strands curve downward
and forward; their original palette follows the selected hair pigment.
Open, closed and alert eyelids use the same attachment and topology, and
the rigid head pose follows the skin. The new part is appended after all
existing material primitives, including oral surfaces, so the previous
primitive order and vertex data are untouched.

![Independent actual GLB closeups before and after](evidence/lower-lashes.png)

The neutral, closed and alert closeups at 0/28 degrees show subtle, sparse
detail rather than a full lash decal. The comparison renderer reports
29/40, 27/30 and 33/33 changed pixels respectively at 368×368. This
original stylized detail is not photorealism or an artist-approved model.
No new dependencies, saved character fields or texture images.

## Geometry and export evidence

The test-first regression failed on the missing lower-lash primitive and
then passed. It checks each of the 22 closed, consistently wound tapered
wedges against its corresponding lower rim root, length of 1–3 mm, tip
direction, unit normals, open/closed/alert states, head pose and hair
pigment. Expression target topology explicitly rejects a missing or
incompatible lower lash mesh. The independent GLB comparison requires
every previous primitive, material, index, attribute byte array, skin and
expression target to remain exact across neutral, blink, alert and open
mouth. All 24 old/new static, skinned and expression-ready exports pass
the Khronos validator, zero errors or warnings. All four new regular and
expression rig pairs, and each independent eyelid endpoint, reconstruct
within 0.087 μm position error and 0.000000121 normal difference.

The new primitive adds 154 vertices and 220 triangles: 8,416 bytes
for a static GLB, about 12,400 bytes for a rigged GLB and about
18,840–20,788 bytes for an expression rig. The full geometry tests and
strict Clippy pass. Scene coverage is 1,692/1,692 lines and 156/156
reported branch outcomes; every other geometry source floor remains
at 100%.

Three alternating serial uninstrumented release benchmark batches,
120 samples per operation: neutral scene 3.877→3.885 ms (+0.20%),
static GLB 4.588→4.603 ms (+0.33%), rigged GLB 5.279→5.298 ms
(+0.37%). Across the other six common/posed-hand measurements,
median changes ranged from −0.35% to +1.41%; these are local CPU
preparation/export observations, not a physical GPU or FPS claim.
[Raw receipts](evidence/lower-lashes-benchmark/).

The integrated browser editor passed 177 real tests (59 each at root,
subpath and Pages path), including the existing expression presets
and exports. All 195 browser GLBs validated without errors or warnings:
189 regular GLBs have only the new lower-lash primitive, six cages
remain exact. All 81 previous browser project snapshots remain
byte-identical. Real Swift and Kotlin host checks and software GLES
passed. All 130 mobile GLBs validated (126 changed only by the new
primitive, four unchanged); 51 preview packet/GLB comparisons passed.
Six expression-preset native pack comparisons matched the desktop's
optimized packer exactly. Three browser/native expression projects
match byte-for-byte; static mesh maximum position difference 0.040 μm,
normal difference 0.00000269, UVs and indices exact. Independent
browser rig reconstruction matched within 0.203 μm, and corresponding
exports across all three browser hosting paths are byte-identical.
Physical mobile devices and Blender import remain unverified.

Both complete isolated desktop panel and keyboard walkthroughs passed,
including expression changes, exact undo/redo, save/reopen, resize,
exports and clean close. All 36 native GLBs validated without errors or
warnings. The 32 ordinary GLBs change only by the additional lower
lash primitive; four cages and all 55 prior project files are byte
identical. The panel and keyboard open-mouth project, static GLB and
rigged GLB match byte-for-byte. Independent skin reconstruction
matched 25,275 vertices (maximum position error 0.087 μm, normal
difference 0.000000121).

All 59 Python diagnostic tests passed. An actual opt-in textured
expression GLB (base finish, lossless compact) from the alert fixture
is 2,326,296 bytes, independently validated without errors or warnings.
The input project's hash is unchanged. The independent reconstruction
checked ten expression-weight/pose combinations including an edited
elbow; all positions and normals were exactly preserved by texturing,
including up to 660 changed lower-lash corners. This checks the
optional development texture tool, not a textured editor viewport.
