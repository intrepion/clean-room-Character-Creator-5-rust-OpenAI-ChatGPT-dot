# Smooth original skin tone variation

Each skin palette now has gentle localized warmth on the original
cheeks, nasal base and ears. The same bind-space calculation colors the
skin and lid surfaces; quantized RGBA multipliers are generated before
pose deformation, so turning the head cannot move the color across the
face. This does not change the original palette, geometry, vertex count,
renderer stride or indexed draw count. Both skin and hair attributes are
standard normalized unsigned-byte COLOR_0 in the static and rigged GLB.
The neutral skin/lid data adds about 48.3 KB to the export.

![Identical model before and after subtle diffuse skin shading](evidence/skin-tone-pilot.png)

Source tests verify bounded color variations, no palette or pose-dependent
shift, matching native packed color factors and rejection of inconsistent
vertex attribute lengths. Both browser URL layouts and native pointer/
keyboard checks pass. No dependencies or external textures added. This
is preliminary original diffuse coloration, not subsurface scattering,
texture microdetail or photorealism.
