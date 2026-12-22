# Eleven-joint body rig pilot

Five new independently editable axes add spine yaw and left/right hip flex
and knee bend. The six-joint skeleton now has eleven joints: root, spine,
head, shoulders/elbows and hips/knees. Head and shoulders inherit spine
rotation, and the knee inherits hip rotation. Lower-body weights fade
through the pelvis; lateral and height bounds keep hanging hands independent.
Leg pivots use the same piecewise leg-length morph as the authored body.

![Eleven-joint pose from the exported static geometry](evidence/fullbody-rig-pilot.png)

Version-3 projects store ten axes in 64 canonical bytes when any new axis is
used. Existing v1 and v2 remain byte-compatible, and neutral extra axes
downgrade exactly to the correct older encoding. On the native editor the
pose page switches with P or its button; keyboard 5–9 operate on the visible
five axes. The browser has all ten sliders. GLB export still produces static
or genuine skinned geometry. Independent comparison reconstructs the export
using the hierarchy, weights and inverse binds; no new dependency is used.
This is not a complete rig: wrists, ankles, digits, facial rigging, IK,
collision checks, balance and animation remain unfinished. Joint bending
can compress surface volume, and the low-detail model remains stylized.
