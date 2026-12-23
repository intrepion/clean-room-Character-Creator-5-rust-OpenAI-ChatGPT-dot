# Exact native desktop inspection angles

Cycle the native viewport's bottom-row angle button or V through front,
left profile, back and right profile. A free orbit labels the control
ORBIT and cycling restores the front orientation. Body/face/hand/foot
framing, zoom and projection remain independent of the angle. Camera
changes do not modify the editable character, history or mesh buffers.

The graphical panel retains its dimensions and existing reference control
hit positions. Its cached geometry only changes when the displayed angle
category changes, not at every free-orbit step. The same renderer and
projection are used in all four orientations; no new pass or dependency.

![Four actual software-rendered desktop orthographic views](evidence/native-view-angles.png)

The model and panel test-first checks pass; the measured session source
has 239/239 lines and 20/20 branches covered and the panel source has
553/553 lines and 98/98 branches covered. The coverage floors rise to
match; Clippy warnings are denied. In the actual isolated panel smoke,
all four views and cached labels differ, with exact pixels returned to
front after cycling and free orbit. All 17 prior panel project files and
six GLBs remain byte-identical. The full keyboard smoke also passed,
with 15 prior project files and six GLBs byte-identical. Existing
renderer software-GLES, desktop and strict Clippy checks pass.
