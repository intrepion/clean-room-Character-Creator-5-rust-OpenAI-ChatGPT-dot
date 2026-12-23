# Original philtral relief

Two softly tapered ridges in the continuous surface now connect the nose
and upper lip around a shallow central groove. They follow the existing
mouth-width and expression controls. The test-first regression samples
both sides of the original forward atlas: each ridge must project at
least 1 mm farther than its central groove and neighboring outer cheek.
The previous smooth surface failed this check; the new surface passes.
This remains a stylized sculpt, not a hollow mouth or photorealistic face.

![Before (top), after (bottom), same character and camera](evidence/philtrum-refinement.png)

Independent exported neutral GLB comparison against the preceding smile
pilot found exactly the same primitive inventory, per-part vertex counts
and all triangle indices. At a 0.1 micrometre comparison tolerance, 43
skin vertices moved (maximum 2.315 mm in the nose-to-lip region). The lips
and division follow the underlying surface; the remaining eight parts
have identical positions. Static export is unchanged at 1,381,508 bytes.
No new dependencies or changes to save format or existing controls.

Geometry regression gates pass, including facial surface coverage 213/213
lines, 12/12 reported branch outcomes. Existing extreme morphs, gaze,
closed topology, articulated rig, fitted outfits, hair and expression
checks passed.

Native panel and keyboard smoke, software wgpu, 38 real browser checks
across both hosting paths, host Swift/Kotlin/JNI project/GLB export and
software GLES all passed. The independent mobile packet matches the desktop
preview exactly (23,885 vertices); cross-backend smile static GLBs match
positions within 0.12 micrometres with identical topology. All 32 tested
neutral/browser exports and four mobile export validations report zero
errors/warnings. Mobile SDK/device acceptance is still pending.
[CPU measurements](benchmarks.md#philtral-relief): neutral scene 3.911 → 3.973 ms (+1.6%); common scene 4.979 → 4.934 ms (-0.9%).
