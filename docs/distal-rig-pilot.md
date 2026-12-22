# Fifteen-joint body rig and pose pages

Independent wrist and ankle flex controls extend the original articulated
hierarchy to fifteen joints. The existing spine yaw can be combined with
spine bend using an authored quaternion composition. A smoothed weight
transition at each wrist and ankle attaches the original connected hand or
foot to its parent elbow or knee, with up to four normalized influences
per vertex. The browser exposes 15 pose axes. On native, P or the page
button cycles Upper, Lower, Distal; keys 5–9 operate on the visible five.
The v4 project (74 bytes) preserves exact v1/v2/v3 compatibility and is
used only when a new axis is nonneutral.

![Combined spine, ankle and wrist pose on the original GLB](evidence/distal-rig-pilot.png)

Both static and skinned GLB export retain the same mesh indices, UVs and
material structure. Independent reconstruction compares the actual
hierarchy, normalized weights, inverse bind matrices and posed geometry.
All four neutral/posed GLBs passed Khronos validation without errors and
warnings. Distal articulation is preliminary, not per-digit rigging or
collision/IK/balance simulation. No new runtime dependencies.

An independent GLB consumer also opened the neutral export, edited only the
left elbow's local rotation by 45°, evaluated the exported weights and
hierarchy, and restored the original rotation. 489 left forearm/hand vertices
moved more than 2 cm, the opposite side and reset were within 0.1 µm of bind,
and the independently edited result matched the editor's static GLB to within
0.17 µm. This check runs in Node without reusing the Rust implementation; it
is not a substitute for an actual Blender import/edit.
