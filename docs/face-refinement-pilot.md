# Original nose and eyelid shape refinement

The nasal base has two shallow authored recesses near the alae instead of
one uninterrupted convex form. The 24.4 mm eyelid aperture is wider than the
previous 22.4 mm pilot, with slightly higher outer corners and asymmetric
upper and lower arcs. The underlying skin opening is enlarged to match.
The 25 mm globe diameter, materials, placement logic and front-face
sampling are unchanged. The forehead/cheek cage and prior neck detail
remain connected and independently morphable.

![Before/after at identical neutral morphs, three angles](evidence/face-refinement-pilot.png)

Test-first checks quantify the paired nasal recess and both eyes' aperture
and outer corner rise; earlier extreme-head, pupil-ray opening, closed
globe and material tests are retained. The actual neutral GLBs passed
independent validation with no errors or warnings. This is original
surface anatomy, not actual hollow nostrils, photorealistic skin, or
finished facial animation. No new dependencies.
