# Original connected foot topology pilot

The old closed oval foot has a fixed mirrored forefoot atlas and five
individually tapered toe sockets along its front band. Adjacent toes share
skin web edges; their proportions and lengths differ from medial big toe
to lateral little toe. The ankle rings transition smoothly from the
existing leg boundary to the regular forefoot atlas. Toes have bounded
slight spread and maintain the connected surface topology under body morphs.

![Connected feet with separate toes from three diagnostic GLB views](evidence/connected-foot-pilot.png)

The test-first forward plane-section regression verifies five separate
toe sections on both feet, positive floor clearance and the prior welded
manifold topology, normal, finite geometry and extreme-morph checks.
Body source coverage reaches 396/396 lines and 48/48 branch outcomes.
Both complete exported GLBs independently validated zero warnings/errors
(39,304 and 39,308 triangles). This first connected toe mesh is intentionally
simple: nails, natural plantar arch, fuller joint shapes, individual
articulation, weights, footwear and intersection checks remain unfinished.
No additional runtime dependencies. Reproduce the independent views with
`python3 graphics/validation/render_diagnostic.py <directory> --feet`.
