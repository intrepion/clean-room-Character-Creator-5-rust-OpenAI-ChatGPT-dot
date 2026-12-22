# Original fitted garment neckline

The original tee used a single horizontal cut across all shoulders.
A curved crew neckline now dips gently in front and covers both shoulders.
Its boundary is clipped on the neutral body atlas, sharing interpolated
vertices along each crossing edge rather than removing whole triangles.
Interior garment vertices retain their original exact positive
normal-offset body anchors; the new rim interpolates those same body
edge anchors. The lower garment, sleeve and waist selection are unchanged.

![Original straight collar versus smoothly clipped curved neckline](evidence/garment-neckline-pilot.png)

Tests first exposed the flat neckline, then verified front/shoulder height
difference, actual edge interpolation, nondegenerate triangles, extreme
morphs and positive clearance under pose. The previous exact anchor checks
still apply to every non-interpolated garment vertex; new edge vertices
must remain within the documented numeric tolerance of the corresponding
posed body edge. All independent static and rigged GLB validation is
unchanged. This is a fitted surface, not draped cloth or simulated seams.
