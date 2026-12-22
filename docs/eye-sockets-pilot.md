# Original integrated eye socket pilot

The original scene had intact skin beneath a forward-projecting globe.
Two clipped apertures now open the front skin only, beneath the overlapping
almond-shaped eyelid annuli. The closed standing-body control cage remains
unchanged, and hair/outfits still use it. Shared cut edge vertices interpolate
deformed positions, normals and UVs. The eye globe's forward pole extends
2.4 mm beyond the original sampled facial surface, rather than 4.4 mm.
Barycentric surface sampling now supplies the skin normal as well as depth,
allowing the lid rim to blend its shading into the surrounding skin.

![Eye sockets in original GLB from three angles](evidence/eye-sockets-pilot.png)

The test-first pupil ray regression verifies the open front skin and the
limited globe depth for both eyes at neutral and simultaneous extreme morphs.
Skin around brow is retained; all prior layered eye topology, palette and
morph regressions remain passing. The clip is topological on the displayed
scene, not a welded integration between the lids and skin; this scene is not
a watertight printing mesh or rigged eye system. Eye shape, eyebrows, lashes,
tear ducts, lips and facial creases need further refinement.

Scene source coverage is 409/409 measured lines and 42/42 branch outcomes.
Both exported complete character GLBs independently validate with zero errors
and warnings (37,476 and 37,480 triangles). The close-ups are diagnostic
renders of the exported GLB, not Blender or hardware acceptance.
