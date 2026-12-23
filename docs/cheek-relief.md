# Original cheekbone and lower-cheek refinement

The lateral cheek now has a smooth malar prominence separated from a soft
submalar recess. The existing body mass control also influences lower-cheek
fullness: fuller faces have a shallower hollow below the cheekbone, while
the bony prominence is less affected. The face still uses the same continuous
control surface, not added plates or disconnected geometry.

![Before (top) and after (bottom), identical neutral character](evidence/cheek-relief.png)

The test-first geometry check previously measured 2.20 mm cheek convexity
and only 0.11 mm recess; the new shape passes the paired >3 mm and >1 mm
thresholds. Both sides of the lower cheek change by more than 2 mm between
body mass extremes without changing atlas indices. Existing extreme morph,
closed mesh, eye socket, outfit, hair, reference and pose tests pass.

Independent neutral exports have identical vertex counts and triangle
indices. At 0.1 micrometre tolerance, 904 skin vertices change locally
(max 4.233 mm); eye placement adapts by 0.061 mm, eyelid skin by at most
0.957 mm, lips and closed division by less than 0.42 mm. Eyebrows, fitted
clothes and hair have exact same vertex positions. Export remains 1,381,508
bytes. This is a stylized original anatomy improvement, not realistic final
acceptance; no new schema or dependencies.

Geometry facial surface coverage 219/219 lines and 14/14 branch outcomes;
all prior floors pass.

All 40 actual browser checks, native panel and keyboard, offscreen wgpu,
Clippy, Swift and Kotlin/JNI hosts and software GLES pass. All 32 browser
and neutral GLBs and four mobile GLBs have zero validator errors/warnings.
Mobile pack and desktop match 23,885 vertices exactly; independent static
and skinned GLB reconstruction and the cross-native/browser smile variant
match within 0.15 micrometres. No mobile SDK/device claim. CPU benchmark:
neutral scene 3.975 → 4.008 ms (+0.8%); common scene 5.237 → 5.246 ms (+0.2%). [Raw results](evidence/cheek-benchmark/).
