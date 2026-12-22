# Torso surface relief

The connected body previously used an elliptical torso section at each ring.
Broad paired chest contours, a small central sternum depression, abdominal
relief, a lumbar recess and paired upper-back relief now vary smoothly with
height and around the body. The underlying ring topology and garment-anchor
construction remain unchanged; shape remains an original, stylized neutral
adult base, not a medically accurate or photorealistic model.

![Before and after in the independent software diagnostic renderer](evidence/torso-relief-pilot.png)

Top: previous surface. Bottom: shaped surface. Front, oblique and side views.
The independent diagnostic shows the chest and waist contours through the
fitted jersey; the remaining shoulder and cloth folds need refinement.

A test-first neutral torso fixture failed with the elliptical sections, then
passed with the new relief. All geometry tests, including extreme poses,
skin topology and matching garment anchors, passed. Body coverage measured
447/447 lines and 48/48 branch outcomes; every other geometry floor passed.
Neutral static and rigged GLB have 24,073 vertices and 45,522 triangles, with
zero Khronos validator errors or warnings and independent skin reconstruction
position error below 0.09 micrometres. Actual Chromium editor root and
subpath suites each passed 14/14. This is software-rendered verification,
not a physical GPU benchmark or Blender import.

Both isolated native panel/keyboard interaction checks and the actual offscreen
wgpu regression passed. The posed browser GLB pair reconstructed within
0.14 micrometres, with matching color data and zero validation errors/warnings.
See [benchmarks](benchmarks.md#broad-torso-relief) for the measured cost.
