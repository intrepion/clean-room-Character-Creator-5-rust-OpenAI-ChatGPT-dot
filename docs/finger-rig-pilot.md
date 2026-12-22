# Connected hand articulation

Each original thumb and finger now has a base and tip bone, attached to its
wrist. The 20 new bones extend the body rig to 35 named joints. Four editor
controls curl the four fingers together or the thumb independently on each
hand; the separate bones remain independently editable in the GLB. The
weights are assigned to the source mesh's actual generated digit rings, not
estimated from nearest-bone distances. Shared socket boundaries stay with
the palm, preserving the original connected topology. The scene and rig
reuse the same generated guides rather than constructing a second body.

![Neutral and curled hand from three viewpoints](evidence/finger-rig-pilot.png)

The browser exposes all 19 axes; native P cycles through four pose pages.
On the hand page, keys 5–8 operate on the four axes and 9 does nothing.
FWRIGHT5 stores the additional four angles only when one is nonzero.
Older canonical files remain byte-for-byte compatible (the neutral static
GLB is unchanged). Both isolated browser routes and native panel/keyboard
exercise the new controls, persistence and exact GLB re-export.
The validator found no errors or warnings on neutral and posed static and
rigged GLBs; an independent consumer reconstructed 20,670 actual vertices
within 0.2 micrometres of their static positions. The joint palette is an
initial authored rig, not a collision-aware grasp system, detailed joint
anatomy, arbitrary per-finger editor controls or verified Blender import.
No runtime dependencies were added.
