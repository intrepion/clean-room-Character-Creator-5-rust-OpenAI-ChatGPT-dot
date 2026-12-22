# Original scalp flow shading

A grouped-lock color pattern follows the original scalp's stable UV atlas
with smooth angular variation and a seamless angular wrap. The quantized
linear color multiplier is shared by the preview and GLB exporter. The
renderer multiplies the existing per-vertex RGB by that factor, retaining
its 36-byte vertex stride, same indexed draw, topology, and material count.
The GLB includes a normalized unsigned-byte RGBA COLOR_0 accessor only on
the hair primitive (approximately 8.7 KB extra on the neutral pilot).
No texture downloads or runtime dependencies.

![Before and after original hair flow, three angles](evidence/hair-flow-pilot.png)

Test-first checks require varied but bounded color, exact matching at the
UV seam, and normalized COLOR_0 export. Renderer tests compare the packed
vertex RGB against the shared multiplier and reject invalid UVs.
An independent GLB consumer verifies matching static and rigged color
attributes and positions. This is preliminary sculpted lock shading,
not individual strand geometry or photorealistic hair.
