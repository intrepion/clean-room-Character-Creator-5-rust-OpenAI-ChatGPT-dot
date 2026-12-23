# Directional sculpted hair pigment and finish

The original four hair silhouettes are unchanged. Previously the same
periodic lock pigment and roughness were applied to every sculpt. The two
swept styles now share a broader thirteen-lock, mirrored pigment flow, with
a slightly smoother satin finish. Close crop uses fine thirty-one-lock,
lower-contrast pigment and a more matte finish. The first short-crop
style and all original palette choices remain unchanged. The per-vertex
pigment follows the neutral scalp atlas and is independent of morphs,
pose or selected pigment palette. No new surface, draw call or dependency.

![Blond swept and close-crop styles before and after, same geometry and view](evidence/hair-style-pigment.png)

The test-first geometry regression rejected the old shared material.
The new two sweep fields have 1,907 matching mirrored grid samples and
1,378 distinct corresponding same-side samples; an entire crown ring
contains 13 sweep versus 31 close-crop pigment peaks. The field is
seamless and stable under head widening and recoloring. Geometry tests
and strict Clippy pass, with hair source 150/150 measured lines and
14/14 reported branch outcomes; all other geometry floors remain exact.

Static and skinned neutral-blond GLBs for all four presets passed the
independent validator (eight exports, zero errors/warnings). The default
style is byte-exact. For swept styles, 2,171/2,199 and 2,241/2,373 hair
tint vertices change, and for close crop 1,761/1,781. The full comparator
requires every byte outside the existing hair COLOR_0 slice and the
hair roughness metadata to remain identical, including all geometry,
rig weights, UVs, nodes and indices. All eight GLBs retain their exact
size. Independent rig reconstruction agrees within 0.087 micrometres.
This is an original sculpted hair-material refinement, not a strand
simulation; the static diagnostic does not demonstrate physical optics.

![Actual browser closeups with one fixed blond palette](evidence/hair-style-browser.png)

Direct browser suites passed 39×2 and a new style/roughness and saved
palette regression at both paths (80 checks). Of 110 previous exported
artifacts, all 32 project files and 72 GLBs are byte-exact; six GLBs
show only the scoped hair changes. Swift and Kotlin host suites passed:
38 project files and 24 camera packets exact; 68 GLBs exact and four
only hair changes. All 32 preview-to-GLB packet checks passed. The
actual desktop packer matches the tinted mobile packet byte-for-byte
(25,399 vertices, 141,372 indices), and software GLES host tests passed.
No physical mobile or desktop GPU launch is claimed from those host tests.
The three non-default presets allocate at most 9,492 bytes of bind-space
pigment in the observed neutral fixtures, reusing the existing color
attribute and GPU packet. Serial scene-performance measurements and
full isolated native interaction verification remain pending.

Integrated with the inherited transactional browser-save implementation,
45 tests passed at each hosting path (90 combined). All 110 direct
project and GLB artifacts match the integrated runs byte-for-byte.
Total directly exercised browser checks: 170. The locally built
uninstrumented scene-benchmark executable is 504 bytes larger
(867,376 → 867,880), while the exported meshes and GLB sizes are unchanged.
Timing is pending a serial run without concurrent builds or tests.

Serial uninstrumented release timing on Omarchy, three alternating
before/after batches of 120 samples per operation, median of batch
medians: neutral scene 4.024→4.029 ms (+0.12%), common swept scene
5.244→5.307 ms (+1.20%), articulated hands/ swept scene 5.253→5.323 ms
(+1.33%). Static export medians vary within 0.83%, rigged export from
-3.61% to +0.16%; these are CPU workload measurements, not displayed FPS.
[Raw CSV and fixture diagnostics](evidence/hair-style-pigment-benchmark/)
are retained. All three fixture fingerprints, mesh vertex/index counts
and GLB byte sizes remain exact.

Both full isolated native editor workflows (panel and keyboard) passed,
including orbit, zoom, morph, pose, hair, save/reopen, resize, export and
clean close. All 32 previous project snapshots remain byte-exact; all
12 native GLB comparisons confirm only the expected hair material
changes. Full renderer and desktop tests and strict desktop Clippy pass.
