# Exact browser inspection angles

The browser viewport's View angle selector snaps the camera directly to
front, left profile, back or right profile, with zero pitch. Existing
orbit and zoom are still available. This is useful for comparing facial
landmarks and silhouettes without manually finding the same viewing angle.
It preserves the selected body part, current zoom and perspective or
orthographic projection. A free orbit changes the selector's status; choosing
a framing button restores the front angle. No change to the working
character, history, project file, geometry or GLB export.

This first UI pilot adds no runtime dependency or additional rendering pass.
The existing canvas draws only when the view changes. A test-first browser
fixture initially failed because the angle selection did not exist. With the
new controls on actual Chromium/software WebGL2, selecting a profile again
reproduced exactly the same viewport pixels after a free orbit. The test
also checks reversed angles, projection, unchanged exports and narrow screen
layout. Native and mobile angle selectors remain follow-up work.

![Three exact orthographic face inspection angles](evidence/view-angles.png)

On Omarchy, the full direct browser checks passed 39/39 at both root and
project subpath (78 tests). TypeScript checking passed and the cache-policy
suite retained 100% measured lines, branches and functions. All 110 prior
project and GLB artifacts are byte-identical. Browser zoom and viewport
resizing preserve the chosen orientation, including a 390-pixel viewport.
