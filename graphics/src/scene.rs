//! Original ocular geometry with distinct sclera, iris, pupil and lids. This
//! pilot renders the eyes in the standing control cage, not a finished face.
use crate::{Mesh, add, cross, g, morph, skin_color, sub, unit, vertical_position};
use formwright_engine::{Appearance, Character, Morph};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;

#[derive(Clone, Debug)]
pub struct Material {
    pub name: &'static str,
    pub color: [f32; 3],
    pub roughness: f32,
}
impl Material {
    pub fn has_vertex_tint(&self) -> bool {
        matches!(self.name, "Original sculpted hair" | "Iris" | "Sclera")
    }
    /// Quantized linear color multiplier shared by preview and GLB.
    pub fn vertex_tint(&self, [u, v]: [f32; 2]) -> [u8; 4] {
        if !self.has_vertex_tint() {
            return [255; 4];
        }
        let u = u.rem_euclid(1.);
        if self.name == "Iris" {
            // Original periodic radial fibers, a dark limbal ring and a
            // subdued warm inner stroma. The iris band shares globe UVs;
            // tint does not move relative to the posed eye or palette.
            let r = ((v * PI - 0.25) / 0.27).clamp(0., 1.);
            let fibers =
                0.5 + 0.5 * (TAU * (19. * u + 0.2 * r + 0.18 * (TAU * (5. * u + r)).sin())).cos();
            let base = (0.78 + 0.22 * fibers)
                * (1. - 0.42 * g(r, 1., 0.17))
                * (1. - 0.13 * g(r, 0., 0.13));
            let warmth = g(r, 0.25, 0.19);
            return [
                (255. * base).round() as u8,
                (255. * base * (1. - 0.05 * warmth)).round() as u8,
                (255. * base * (1. - 0.10 * warmth)).round() as u8,
                255,
            ];
        }
        if self.name == "Sclera" {
            // Soft limbal shadow and slight peripheral warmth, evaluated
            // in the original globe UV atlas rather than screen space.
            // Broad periodic variation avoids a flat, paper-white surface.
            let theta = v * PI;
            let rim = g(theta, 0.52, 0.14);
            let periphery = g(theta, 1.20, 0.30)
                * (0.84 + 0.16 * (TAU * (3. * u + 0.16 * (TAU * u).sin())).cos());
            return [
                (255. * (1. - 0.035 * rim)).round() as u8,
                (255. * (1. - 0.035 * rim - 0.06 * periphery)).round() as u8,
                (255. * (1. - 0.025 * rim - 0.10 * periphery)).round() as u8,
                255,
            ];
        }
        // Smooth grouped locks following the stable scalp atlas. The
        // integer angular frequencies meet exactly across the UV seam.
        let phase = TAU * (17. * u + 2.2 * v + 0.16 * (TAU * (3. * u + v)).sin());
        let lock = (0.5 + 0.5 * phase.cos()).powi(2);
        let broad = 0.5 + 0.5 * (TAU * (5. * u - 1.4 * v)).cos();
        let tint = ((0.67 + 0.27 * lock + 0.06 * broad) * 255.).round() as u8;
        [tint, tint, tint, 255]
    }
}
#[derive(Clone, Debug)]
pub struct Part {
    pub mesh: Mesh,
    pub material: Material,
    /// Optional bind-surface color multipliers; poses never regenerate them.
    pub tints: Option<Vec<[u8; 4]>>,
}
impl Part {
    pub fn vertex_tint(&self, index: usize) -> [u8; 4] {
        self.tints.as_ref().map_or_else(
            || self.material.vertex_tint(self.mesh.uvs[index]),
            |t| t[index],
        )
    }
    /// Compact normalized linear RGB and roughness for preview only.
    /// Callers validate finite, bounded material values before packing.
    pub fn preview_material(&self, index: usize) -> [u16; 4] {
        let tint = self.vertex_tint(index);
        let color = std::array::from_fn::<_, 3, _>(|k| {
            self.material.color[k] * (f32::from(tint[k]) / 255.)
        });
        [color[0], color[1], color[2], self.material.roughness].map(|v| (v * 65535.).round() as u16)
    }
}
#[derive(Clone, Debug)]
pub struct Scene {
    pub parts: Vec<Part>,
}
const SIDES: usize = 48;
const RADIUS: f32 = 0.0125;
fn empty() -> Mesh {
    Mesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    }
}
fn part(name: &'static str, color: [f32; 3], roughness: f32) -> Part {
    Part {
        mesh: empty(),
        tints: None,
        material: Material {
            name,
            color,
            roughness,
        },
    }
}
fn append(target: &mut Mesh, source: Mesh) {
    let offset = target.positions.len() as u32;
    target.positions.extend(source.positions);
    target.normals.extend(source.normals);
    target.uvs.extend(source.uvs);
    target
        .indices
        .extend(source.indices.into_iter().map(|i| i + offset));
}
fn body_y(character: &Character, y: f32) -> f32 {
    let height = 1.0 + 0.10 * morph(character, Morph::Height);
    let y = y / height;
    let delta = 0.08 * morph(character, Morph::LegLength);
    (y + delta * (1.79 - y).max(0.0) / (1.79 - 0.91)) * height
}
/// Head inspection target on the camera's vertical orbit axis. Uses the
/// same head/spine transform as the face attachments, not a rebuilt mesh.
pub fn face_view_target(character: &Character) -> f32 {
    let y = body_y(character, vertical_position(character, 1.650));
    let rig = crate::pose::Rig::new(character, &[]);
    rig.skin(
        [0., y, 0.],
        [0., 1., 0.],
        crate::pose::Weights {
            joints: [1, 0, 0, 0],
            values: [1., 0., 0., 0.],
        },
    )
    .0[1]
}
// Find the front-most skin surface using actual sampled triangles. This
// anchors the geometry to the deformed cage rather than a static face position.
#[derive(Clone, Copy)]
struct SurfaceTriangle {
    p: [[f32; 3]; 3],
    n: [[f32; 3]; 3],
    projection: [f32; 5],
    bounds: [f32; 4],
}
impl SurfaceTriangle {
    fn new(p: [[f32; 3]; 3], n: [[f32; 3]; 3]) -> Self {
        let [a, b, c] = p;
        let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
        let (vx, vy) = (c[0] - a[0], c[1] - a[1]);
        let det = ux * vy - uy * vx;
        // Avoid bounds rejection for near-parallel projected edges.
        // For the ordinary face surface, this padding is much wider
        // than the sampler's barycentric edge tolerance and float noise.
        let bounds = if det.abs() > 0.001 * (ux.abs() + uy.abs()) * (vx.abs() + vy.abs()) {
            let range = |axis: usize| {
                let lo = a[axis].min(b[axis]).min(c[axis]);
                let hi = a[axis].max(b[axis]).max(c[axis]);
                let pad = 0.0001 * (1. + lo.abs() + hi.abs() + hi - lo);
                [lo - pad, hi + pad]
            };
            let [xmin, xmax] = range(0);
            let [ymin, ymax] = range(1);
            [xmin, xmax, ymin, ymax]
        } else {
            [
                f32::NEG_INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::INFINITY,
            ]
        };
        Self {
            p,
            n,
            projection: [ux, uy, vx, vy, det],
            bounds,
        }
    }
}
fn face_patch(mesh: &Mesh, x: f32, y: f32, rx: f32, ry: f32) -> Vec<SurfaceTriangle> {
    mesh.indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|tri| {
            // Most body triangles are outside the facial height range.
            // Reject those first and copy positions only for selected triangles.
            let p = tri.map(|i| &mesh.positions[i as usize]);
            (p.iter().any(|p| p[1] >= y - ry)
                && p.iter().any(|p| p[1] <= y + ry)
                && p.iter().any(|p| p[0] >= x - rx)
                && p.iter().any(|p| p[0] <= x + rx))
            .then(|| SurfaceTriangle::new(p.map(|p| *p), tri.map(|i| mesh.normals[i as usize])))
        })
        .collect()
}
fn front_sample(patch: &[SurfaceTriangle], x: f32, y: f32) -> Option<(f32, [f32; 3])> {
    let mut best: Option<(f32, [f32; 3])> = None;
    for &SurfaceTriangle {
        p: [a, b, c],
        n,
        projection: [ux, uy, vx, vy, det],
        bounds: [xmin, xmax, ymin, ymax],
    } in patch
    {
        if x < xmin || x > xmax || y < ymin || y > ymax {
            continue;
        }
        if det.abs() < 1e-12 {
            continue;
        }
        let (px, py) = (x - a[0], y - a[1]);
        let u = (px * vy - py * vx) / det;
        let v = (ux * py - uy * px) / det;
        if u >= -1e-5 && v >= -1e-5 && u + v <= 1. + 1e-5 {
            let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
            if best.is_none_or(|(p, _)| z > p) {
                best = Some((
                    z,
                    unit(std::array::from_fn(|i| {
                        n[0][i] + u * (n[1][i] - n[0][i]) + v * (n[2][i] - n[0][i])
                    })),
                ));
            }
        }
    }
    best
}
fn vertex(mesh: &mut Mesh, p: [f32; 3], n: [f32; 3], uv: [f32; 2]) -> u32 {
    let i = mesh.positions.len() as u32;
    mesh.positions.push(p);
    mesh.normals.push(n);
    mesh.uvs.push(uv);
    i
}
fn angle(side: usize) -> (f32, f32) {
    angle_with_sides(side, SIDES)
}
fn angle_with_sides(side: usize, sides: usize) -> (f32, f32) {
    if side == 0 || side == sides {
        (0.0, 1.0)
    } else {
        (TAU * side as f32 / sides as f32).sin_cos()
    }
}
// A band on the globe. Adjacent material regions meet at exact positions;
// polar caps are triangle fans, not degenerate latitude rings.
fn globe_band(center: [f32; 3], first: f32, last: f32, steps: usize) -> Mesh {
    globe_band_sides(center, first, last, steps, SIDES)
}
fn globe_band_sides(center: [f32; 3], first: f32, last: f32, steps: usize, sides: usize) -> Mesh {
    let mut mesh = empty();
    let stride = sides + 1;
    let start = usize::from(first == 0.0);
    let end = steps - usize::from(last == PI);
    let north = if first == 0.0 {
        Some(vertex(
            &mut mesh,
            [center[0], center[1], center[2] + RADIUS],
            [0., 0., 1.],
            [0.5, 0.],
        ))
    } else {
        None
    };
    let ring_start = mesh.positions.len() as u32;
    for i in start..=end {
        let t = if i == 0 {
            first
        } else if i == steps {
            last
        } else {
            first + (last - first) * i as f32 / steps as f32
        };
        let (s, c) = t.sin_cos();
        for j in 0..=sides {
            let (v, u) = angle_with_sides(j, sides);
            let n = [s * u, s * v, c];
            let p = add(center, n.map(|a| a * RADIUS));
            vertex(&mut mesh, p, n, [j as f32 / sides as f32, t / PI]);
        }
    }
    if let Some(pole) = north {
        for j in 0..sides as u32 {
            mesh.indices
                .extend([pole, ring_start + j, ring_start + j + 1]);
        }
    }
    for i in 0..end - start {
        for j in 0..sides {
            let a = ring_start + (i * stride + j) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    if last == PI {
        let pole = vertex(
            &mut mesh,
            [center[0], center[1], center[2] - RADIUS],
            [0., 0., -1.],
            [0.5, 1.],
        );
        let base = ring_start + ((end - start) * stride) as u32;
        for j in 0..sides as u32 {
            mesh.indices.extend([base + j, pole, base + j + 1]);
        }
    }
    mesh
}
// Lid annulus: almond aperture over the globe, outer rim lies on the sampled
// skin. Its preliminary seam is explicit; later weld it to face topology.
fn eyelid(skin: &[SurfaceTriangle], center: [f32; 3], opening: f32, closure: f32) -> Option<Mesh> {
    const ROWS: usize = 4;
    let mut mesh = empty();
    let stride = SIDES + 1;
    for row in 0..=ROWS {
        let t = row as f32 / ROWS as f32;
        for j in 0..=SIDES {
            let (s, c) = angle(j);
            let inner_x = 0.0122 * c;
            let vertical = if s >= 0. { 0.0055 } else { 0.0049 };
            // The upper arc is fuller toward the medial canthus; the
            // lower arc is fuller laterally. Mirrored relative to the
            // centerline, independent of spacing and the existing tilt.
            let arc = 1. - 0.22 * center[0].signum() * c * s.signum();
            let inner_y = vertical * opening * s * (0.75 + 0.25 * s.abs()) * arc
                + center[0].signum() * 0.0008 * c;
            let dx = inner_x + (0.017 * c - inner_x) * t;
            let mut dy = inner_y + (0.011 * s - inner_y) * t;
            // Both lids meet on a slightly lowered, sloped seam. The upper
            // lid travels farther; the fixed outer ring stays attached.
            if closure > 0. {
                let seam = center[0].signum() * 0.0008 * c - 0.0016 * opening * s.abs();
                dy += (seam - inner_y) * closure * (1. - t);
            } else if closure < 0. {
                let lift = if s >= 0. { 0.0015 } else { 0.0005 };
                dy += lift * -closure * s * (1. - t);
            }
            let x = center[0] + dx;
            let y = center[1] + dy;
            let (face, skin_normal) = front_sample(skin, x, y)?;
            let face = face + (0.00008 + 0.00022 * (1. - t));
            let radial = RADIUS * RADIUS - dx * dx - dy * dy;
            let ball = center[2] + radial.max(0.0).sqrt() + 0.00045;
            // Sculpt shallow orbicularis lid rolls on the existing annulus.
            // The upper fold relaxes on closure. Both fade exactly at the
            // canthi, inner rim and outer sampled attachment; the added
            // positive depth cannot reduce the original globe clearance.
            let fade = 4. * t * (1. - t);
            let upper_fold =
                0.00055 * s.max(0.).powi(2) * g(t, 0.5, 0.20) * (1. - 0.40 * closure.max(0.));
            let lower_roll = 0.00028 * (-s).max(0.).powi(2) * g(t, 0.25, 0.18);
            let z = (if radial > 0.0 { face.max(ball) } else { face })
                + fade * (upper_fold + lower_roll);
            vertex(
                &mut mesh,
                [x, y, z],
                skin_normal,
                [j as f32 / SIDES as f32, t],
            );
        }
    }
    for row in 0..ROWS {
        for j in 0..SIDES {
            let a = (row * stride + j) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let mut normals = vec![[0.; 3]; mesh.positions.len()];
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| i as usize);
        let n = cross(
            sub(mesh.positions[b], mesh.positions[a]),
            sub(mesh.positions[c], mesh.positions[a]),
        );
        for j in [a, b, c] {
            normals[j] = add(normals[j], n);
        }
    }
    for row in 0..=ROWS {
        let a = row * stride;
        let b = a + SIDES;
        let n = add(normals[a], normals[b]);
        normals[a] = n;
        normals[b] = n;
    }
    // Shade the outermost lid rim as the underlying skin, with a gradual
    // transition from the actual folded lid normals to the sampled face.
    for (i, n) in normals.into_iter().enumerate() {
        let t = ((i / stride) as f32 / ROWS as f32 - 0.5) * 2.;
        let blend = t.clamp(0., 1.);
        let folded = unit(n);
        let base = mesh.normals[i];
        mesh.normals[i] = unit(std::array::from_fn(|j| {
            folded[j] + (base[j] - folded[j]) * blend
        }));
    }
    Some(mesh)
}
// Original tapered upper lash wedges. Their roots are sampled directly
// from the inner eyelid rim, so eye spacing/opening and bind-space pose
// use the same attachment. Three-sided cross sections avoid decal/culling
// ambiguity and add only 294 vertices for both eyes.
fn upper_lashes(lid: &Mesh, side: f32, closure: f32) -> Mesh {
    let mut mesh = empty();
    for j in 2..=22 {
        let root = lid.positions[j];
        let (s, c) = angle(j);
        let direction = unit([
            0.30 * c,
            0.20 + 0.34 * s - closure.max(0.) * (0.36 + 0.30 * s),
            0.92,
        ]);
        let a = unit(cross([0., 1., 0.], direction));
        let b = cross(direction, a);
        let length = (0.0030 + 0.0013 * s + 0.0007 * side * c) * [0.84, 1.04, 0.94, 1.0][j % 4];
        let mid = add(
            add(root, direction.map(|v| v * length * 0.60)),
            [0., 0.0004, 0.],
        );
        let tip = add(add(root, direction.map(|v| v * length)), [0., 0.0009, 0.]);
        lash_wedge(
            &mut mesh,
            [root, mid, tip],
            [direction, a, b],
            [0.00012, 0.000055],
        );
    }
    mesh
}
// Shorter, sparser lower lashes follow the lower rim, including the
// closed-lid seam. Their tip curves away from the upper lash layer.
fn lower_lashes(lid: &Mesh, side: f32, closure: f32) -> Mesh {
    let mut mesh = empty();
    for j in (26..=46).step_by(2) {
        let root = lid.positions[j];
        let (s, c) = angle(j);
        let direction = unit([0.35 * c, -0.32 + 0.20 * s - 0.08 * closure.max(0.), 0.88]);
        let a = unit(cross([0., 1., 0.], direction));
        let b = cross(direction, a);
        let length =
            (0.00145 - 0.00045 * s + 0.00025 * side * c) * [0.89, 1.05, 0.95, 1.][(j / 2) % 4];
        let mid = add(
            add(root, direction.map(|v| v * length * 0.60)),
            [0., -0.00010, 0.],
        );
        let tip = add(add(root, direction.map(|v| v * length)), [0., -0.00025, 0.]);
        lash_wedge(
            &mut mesh,
            [root, mid, tip],
            [direction, a, b],
            [0.000080, 0.000035],
        );
    }
    mesh
}
fn lash_wedge(
    mesh: &mut Mesh,
    [root, mid, tip]: [[f32; 3]; 3],
    [direction, a, b]: [[f32; 3]; 3],
    radii: [f32; 2],
) {
    let base = mesh.positions.len() as u32;
    for (centre, radius, t) in [(root, radii[0], 0.), (mid, radii[1], 0.60)] {
        for k in 0..3 {
            let (sn, cs) = (TAU * k as f32 / 3.).sin_cos();
            let n = add(a.map(|v| v * cs), b.map(|v| v * sn));
            vertex(
                mesh,
                add(centre, n.map(|v| v * radius)),
                n,
                [k as f32 / 3., t],
            );
        }
    }
    vertex(mesh, tip, direction, [0.5, 1.]);
    mesh.indices.extend([base, base + 2, base + 1]);
    for k in 0..3 {
        let next = (k + 1) % 3;
        let (a, b, c, d) = (base + k, base + next, base + k + 3, base + next + 3);
        mesh.indices.extend([a, b, c, b, d, c, c, d, base + 6]);
    }
}
// Open only the forward-facing skin under the eyelid annuli, preserving
// the original closed standing control cage and its garment/scalp atlas.
// The cut ellipse is slightly wider than the almond aperture and lies
// under the surrounding eyelid; back-of-head vertices always stay outside.
fn eye_openings(skin: &Mesh, distance: f32, y: f32, opening: f32) -> Mesh {
    let signed: Vec<_> = skin
        .positions
        .iter()
        .map(|p| {
            let u = (p[0].abs() - distance) / 0.0145;
            let v = (p[1] - y) / (0.0083 * (1. + 0.6 * (opening - 1.)));
            (u * u + v * v - 1.).max((0.025 - p[2]) * 100.)
        })
        .collect();
    clip_front_openings(skin, &signed)
}
fn clip_front_openings(skin: &Mesh, signed: &[f32]) -> Mesh {
    let mut mesh = empty();
    let mut map = vec![u32::MAX; skin.positions.len()];
    let mut edges = BTreeMap::<(u32, u32), u32>::new();
    for &triangle in skin.indices.as_chunks::<3>().0 {
        let mut polygon = [0u32; 4];
        let mut count = 0usize;
        for j in 0..3 {
            let a = triangle[j];
            let b = triangle[(j + 1) % 3];
            let da = signed[a as usize];
            let db = signed[b as usize];
            if da >= 0. {
                let i = a as usize;
                if map[i] == u32::MAX {
                    map[i] = vertex(&mut mesh, skin.positions[i], skin.normals[i], skin.uvs[i]);
                }
                polygon[count] = map[i];
                count += 1;
            }
            if (da >= 0.) != (db >= 0.) {
                let (lo, hi) = (a.min(b), a.max(b));
                polygon[count] = *edges.entry((lo, hi)).or_insert_with(|| {
                    let (a, b) = (lo as usize, hi as usize);
                    let t = (signed[a] / (signed[a] - signed[b])).clamp(0.0001, 0.9999);
                    let pos = std::array::from_fn(|j| {
                        skin.positions[a][j] + (skin.positions[b][j] - skin.positions[a][j]) * t
                    });
                    let normal = unit(std::array::from_fn(|j| {
                        skin.normals[a][j] + (skin.normals[b][j] - skin.normals[a][j]) * t
                    }));
                    let uv = std::array::from_fn(|j| {
                        skin.uvs[a][j] + (skin.uvs[b][j] - skin.uvs[a][j]) * t
                    });
                    vertex(&mut mesh, pos, normal, uv)
                });
                count += 1;
            }
        }
        for j in 1..count.saturating_sub(1) {
            mesh.indices
                .extend([polygon[0], polygon[j], polygon[j + 1]]);
        }
    }
    mesh
}
// Tapered painted-surface ribbons, sampled against the actual morphed
// head. These are original flat material landmarks, not strand or makeup
// textures. Near-pointed ends retain a small nondegenerate width.
fn facial_ribbon(
    skin: &[SurfaceTriangle],
    x: f32,
    rx: f32,
    offset: f32,
    bounds: impl Fn(f32) -> [f32; 2],
) -> Option<Mesh> {
    const STEPS: usize = 32;
    const ROWS: usize = 3;
    let stride = ROWS + 1;
    let mut mesh = empty();
    for j in 0..=STEPS {
        let u = j as f32 / STEPS as f32 * 2. - 1.;
        let [lower, upper] = bounds(u);
        for k in 0..=ROWS {
            let t = k as f32 / ROWS as f32;
            let px = x + rx * u;
            let py = lower + (upper - lower) * t;
            let (z, n) = front_sample(skin, px, py)?;
            vertex(
                &mut mesh,
                [px, py, z + offset],
                n,
                [j as f32 / STEPS as f32, t],
            );
        }
    }
    for j in 0..STEPS {
        for k in 0..ROWS {
            let a = (j * stride + k) as u32;
            let b = a + stride as u32;
            let c = a + 1;
            mesh.indices.extend([a, b, c, b, b + 1, c]);
        }
    }
    Some(mesh)
}
// Original individually tapered eyebrow strokes, in two staggered
// rows rather than one solid painted polygon. Each point samples the
// actual deformed skin surface, keeping the brow attached to all morphs.
fn brow_strands(
    patch: &[SurfaceTriangle],
    x: f32,
    rx: f32,
    brow_y: f32,
    height: f32,
    sign: f32,
) -> Option<Mesh> {
    let mut mesh = empty();
    let sample = |a: f32, t: f32| {
        let arch = 0.005 * g(a, 0.3, 0.75) - 0.0015 * a;
        let width = (0.0003 + 0.0034 * (1. - a * a)) * height;
        [
            x + sign * rx * a,
            brow_y + arch * height + (t - 0.5) * width,
        ]
    };
    for row in 0..2 {
        for i in 0..32 {
            let a = -0.98 + 1.78 * (i as f32 + 0.18 + 0.53 * row as f32) / 32.;
            let tip_a =
                (a + 0.14 + 0.025 * row as f32 + [0., 0.018, -0.012, 0.009][i % 4]).min(0.995);
            let root = sample(a, 0.10 + 0.34 * row as f32);
            let tip = sample(tip_a, 0.70 + 0.25 * row as f32);
            let dx = tip[0] - root[0];
            let dy = tip[1] - root[1];
            let length = (dx * dx + dy * dy).sqrt();
            let across = [-dy / length, dx / length];
            let mid = [
                (root[0] + tip[0]) * 0.5,
                (root[1] + tip[1]) * 0.5 + 0.00015 * height,
            ];
            let width = 0.00042 * (0.75 + 0.25 * (1. - a * a));
            let base = mesh.positions.len() as u32;
            for (centre, width, t) in [(root, width, 0.), (mid, width * 0.62, 0.5)] {
                for s in [-1., 1.] {
                    let px = centre[0] + across[0] * width * s;
                    let py = centre[1] + across[1] * width * s;
                    let (z, n) = front_sample(patch, px, py)?;
                    vertex(&mut mesh, [px, py, z + 0.00045], n, [(s + 1.) * 0.5, t]);
                }
            }
            let (z, n) = front_sample(patch, tip[0], tip[1])?;
            vertex(&mut mesh, [tip[0], tip[1], z + 0.00045], n, [0.5, 1.]);
            mesh.indices.extend([
                base,
                base + 2,
                base + 1,
                base + 1,
                base + 2,
                base + 3,
                base + 2,
                base + 4,
                base + 3,
            ]);
        }
    }
    Some(mesh)
}
// Add genuine rounded volume to the existing vermilion ribbons while
// keeping their outer/inner boundaries attached and the aperture clear.
// Recompute lighting normals from the displaced surface, blending back
// to the sampled head normals at the corners and outermost edge.
fn lip_relief(mesh: &mut Mesh, character: &Character) {
    let half = mesh.positions.len() / 2;
    let scale = (1. + 0.40 * morph(character, Morph::LipFullness))
        * (1. + 0.18 * morph(character, Morph::JawOpening).min(0.));
    for (i, (p, &[u, t])) in mesh.positions.iter_mut().zip(&mesh.uvs).enumerate() {
        let fullness = if i < half { 0.0014 } else { 0.0018 };
        let taper = (1. - (2. * u - 1.).powi(2)).max(0.);
        p[2] += fullness * scale * taper * (PI * t).sin().max(0.);
    }
    let mut normals = vec![[0.; 3]; mesh.positions.len()];
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| i as usize);
        let normal = cross(
            sub(mesh.positions[b], mesh.positions[a]),
            sub(mesh.positions[c], mesh.positions[a]),
        );
        for i in [a, b, c] {
            normals[i] = add(normals[i], normal);
        }
    }
    for (i, ((normal, surface), &[u, t])) in mesh
        .normals
        .iter_mut()
        .zip(normals)
        .zip(&mesh.uvs)
        .enumerate()
    {
        let outer = if i < half { t } else { 1. - t };
        let mix = (1. - (2. * u - 1.).powi(2)) * (1. - outer.powi(3));
        *normal = unit(add(
            normal.map(|v| v * (1. - mix)),
            unit(surface).map(|v| v * mix),
        ));
    }
}
fn mouth_width(character: &Character) -> f32 {
    0.028
        * (1. + 0.16 * morph(character, Morph::JawWidth))
        * (1. + 0.20 * morph(character, Morph::MouthWidth))
}
fn mouth_line(character: &Character, y: f32, height: f32, u: f32) -> f32 {
    y + (0.001 * g(u.abs(), 0.4, 0.35) + crate::smile_curve(character, u)) * height
}
fn mouth_gap(character: &Character, height: f32, u: f32) -> f32 {
    0.018 * morph(character, Morph::JawOpening).max(0.) * height * (1. - u * u).max(0.05)
}
fn mouth_opening(skin: Mesh, character: &Character) -> Mesh {
    if morph(character, Morph::JawOpening) <= 0. {
        return skin;
    }
    let height = 1. + 0.10 * morph(character, Morph::Height);
    let y = body_y(character, vertical_position(character, 1.596));
    let half_width = mouth_width(character);
    let signed: Vec<_> = skin
        .positions
        .iter()
        .map(|p| {
            let u = p[0] / half_width;
            let gap = mouth_gap(character, height, u);
            let line = mouth_line(character, y, height, u);
            // The lips use this same tapered top and bottom edge.
            // Signed distances in metres avoid distorting the contour near corners.
            ((u.abs() - 1.) * half_width)
                .max(p[1] - line)
                .max(line - gap - p[1])
                .max(0.025 - p[2])
        })
        .collect();
    clip_front_openings(&skin, &signed)
}
// A compact authored rounded crown: scale a closed original UV globe and
// square the incisor silhouette gently. The transformed implicit gradient
// supplies unit normals, including at the pole and zero coordinates.
fn oral_shape(center: [f32; 3], radii: [f32; 3], exponent: f32) -> Mesh {
    let mut mesh = globe_band_sides([0.; 3], 0., PI, 6, 16);
    for (p, n) in mesh.positions.iter_mut().zip(&mut mesh.normals) {
        let q = p.map(|v| (v / RADIUS).clamp(-1., 1.));
        let exponents = [exponent, exponent, 1.];
        *p = std::array::from_fn(|i| {
            center[i] + radii[i] * q[i].signum() * q[i].abs().powf(exponents[i])
        });
        *n = unit(std::array::from_fn(|i| {
            q[i].signum() * q[i].abs().powf(2. - exponents[i]) / (exponents[i] * radii[i])
        }));
    }
    mesh
}
// Two shallow closed gingival arches back the crowns without moving the
// tooth or tongue meshes. Follow the same lip and dental clearance fields.
fn gingival_arch(
    patch: &[SurfaceTriangle],
    character: &Character,
    y: f32,
    height: f32,
    width: f32,
    upper: bool,
) -> Option<Mesh> {
    let center_y = |x: f32| {
        let u = x / width;
        let top = mouth_line(character, y, height, u);
        let open = mouth_gap(character, height, u);
        let recess = ((0.0037 * 1.75 + 0.0001 + 0.0024 + 0.0028) * height - open).max(0.) * 0.5;
        if upper {
            top + (0.0037 * 0.82 - 0.0024) * height + recess
        } else {
            top - open + (0.0028 - 0.0037 * 0.75 * 0.82) * height - recess
        }
    };
    let mut mesh = oral_shape([0.; 3], [width * 0.78, 0.0017 * height, 0.0009], 1.);
    let mut ymin = f32::INFINITY;
    let mut ymax = f32::NEG_INFINITY;
    for p in &mut mesh.positions {
        p[1] += center_y(p[0]);
        ymin = ymin.min(p[1]);
        ymax = ymax.max(p[1]);
    }
    // Retain only triangles whose very same conservative sampler bounds
    // can cover any vertex of this row; preserve original triangle order.
    let row_patch: Vec<_> = patch
        .iter()
        .copied()
        .filter(|t| t.bounds[3] >= ymin && t.bounds[2] <= ymax)
        .collect();
    for (p, n) in mesh.positions.iter_mut().zip(&mut mesh.normals) {
        let x = p[0];
        let (front, surface) = front_sample(&row_patch, x, p[1])?;
        // Follow the actual uncut surface and sit behind enamel, but ahead of
        // the dark cavity lining. Transform the normal through the arch shear.
        p[2] += front - 0.0046;
        let slope = (center_y(x + 0.0001) - center_y(x - 0.0001)) / 0.0002;
        let nz = surface[2].max(0.15);
        *n = unit([
            n[0] - slope * n[1] + surface[0] / nz * n[2],
            n[1] + surface[1] / nz * n[2],
            n[2],
        ]);
    }
    Some(mesh)
}
fn oral_anatomy(skin: &Mesh, character: &Character) -> Option<[Part; 4]> {
    let height = 1. + 0.10 * morph(character, Morph::Height);
    let y = body_y(character, vertical_position(character, 1.596));
    let width = mouth_width(character);
    let gap = mouth_gap(character, height, 0.);
    let patch = face_patch(skin, 0., y, width + 0.003, 0.014 + gap);
    let mut upper = part("Upper teeth", [0.79, 0.73, 0.61], 0.36);
    let mut lower = part("Lower teeth", [0.75, 0.69, 0.58], 0.41);
    let mut tongue = part("Tongue", [0.31, 0.075, 0.10], 0.58);
    // Six anterior crowns on each jaw. The root is deliberately inside
    // the uncut head surface; only the skin aperture reveals them.
    for sign in [-1., 1.] {
        for (index, (u, crown_width, crown_height)) in [
            (0.125, 0.120, 0.0037),
            (0.375, 0.116, 0.0032),
            (0.625, 0.105, 0.0036),
        ]
        .into_iter()
        .enumerate()
        {
            let u = sign * u;
            let x = u * width;
            let top = mouth_line(character, y, height, u);
            let open = mouth_gap(character, height, u);
            // A narrow aperture reveals the incisal edges, not overlapping
            // crowns. Keep tooth size fixed and slide the roots behind
            // their respective lips until opposing crowns have room.
            let separation = (crown_height * 1.75 + 0.0001 + 0.0024 + 0.0028) * height;
            let recess = (separation - open).max(0.) * 0.5;
            let upper_y = top - 0.0024 * height + recess;
            let lower_y = top - open + 0.0028 * height - recess;
            let upper_z = front_sample(&patch, x, upper_y)?.0 - 0.00335;
            let lower_z = front_sample(&patch, x, lower_y)?.0 - 0.0037;
            let crown_exponent = if index == 2 { 0.9 } else { 0.58 };
            append(
                &mut upper.mesh,
                oral_shape(
                    [x, upper_y, upper_z],
                    [width * crown_width, height * crown_height, 0.0015],
                    crown_exponent,
                ),
            );
            append(
                &mut lower.mesh,
                oral_shape(
                    [x, lower_y, lower_z],
                    [
                        width * crown_width * 0.90,
                        height * crown_height * 0.75,
                        0.00135,
                    ],
                    crown_exponent,
                ),
            );
        }
    }
    let ty = y - gap + (gap * 0.44).min(0.007) * height;
    let tz = front_sample(&patch, 0., ty)?.0 - 0.0057;
    append(
        &mut tongue.mesh,
        oral_shape(
            [0., ty, tz],
            [width * 0.42, (gap * 0.23).clamp(0.0001, 0.0038), 0.0012],
            1.,
        ),
    );
    let mut gingiva = part("Gingiva", [0.39, 0.105, 0.12], 0.62);
    for upper_row in [true, false] {
        append(
            &mut gingiva.mesh,
            gingival_arch(&patch, character, y, height, width, upper_row)?,
        );
    }
    Some([upper, lower, tongue, gingiva])
}

fn face_landmarks(
    skin: &Mesh,
    character: &Character,
    eye_distance: f32,
    color: [f32; 3],
) -> Option<[Part; 3]> {
    let height = 1. + 0.10 * morph(character, Morph::Height);
    let brow_y = body_y(
        character,
        vertical_position(
            character,
            1.682 + 0.009 * morph(character, Morph::BrowHeight),
        ),
    );
    let mut brows = part("Eyebrows", crate::hair::brow_color(character), 0.85);
    for sign in [-1., 1.] {
        let x = sign * eye_distance;
        let rx = 0.016 * (1. + 0.13 * morph(character, Morph::HeadWidth));
        let patch = face_patch(skin, x, brow_y, rx + 0.003, 0.014);
        append(
            &mut brows.mesh,
            brow_strands(&patch, x, rx, brow_y, height, sign)?,
        );
    }
    let mouth_y = body_y(character, vertical_position(character, 1.596));
    let jaw = morph(character, Morph::JawOpening);
    let lip_fullness =
        (1. + 0.40 * morph(character, Morph::LipFullness)) * (1. + 0.18 * jaw.min(0.));
    let half_width = mouth_width(character);
    let patch = face_patch(
        skin,
        0.,
        mouth_y,
        half_width + 0.003,
        0.014 + 0.022 * jaw.max(0.),
    );
    let mut lips = part("Lips", color, 0.59);
    let lip_color = [color[0] * 0.85, color[1] * 0.68, color[2] * 0.70];
    append(
        &mut lips.mesh,
        facial_ribbon(&patch, 0., half_width, 0.00065, |u| {
            let taper = (1. - u * u).max(0.05);
            let line = mouth_y
                + (0.001 * g(u.abs(), 0.4, 0.35) + crate::smile_curve(character, u)) * height;
            let cupid = 0.0034 + 0.0017 * g(u.abs(), 0.36, 0.23);
            let overlap = (mouth_gap(character, height, u) * 0.20).min(0.00125);
            [
                line + 0.00022 - overlap,
                line + 0.00022 + cupid * taper * height * lip_fullness,
            ]
        })?,
    );
    append(
        &mut lips.mesh,
        facial_ribbon(&patch, 0., half_width, 0.00065, |u| {
            let taper = (1. - u * u).max(0.05);
            let line = mouth_y
                + (0.001 * g(u.abs(), 0.4, 0.35) + crate::smile_curve(character, u)) * height;
            let lower = line - mouth_gap(character, height, u);
            let overlap = (mouth_gap(character, height, u) * 0.20).min(0.00125);
            [
                lower - 0.00022 - 0.0052 * taper * height * lip_fullness,
                lower - 0.00022 + overlap,
            ]
        })?,
    );
    // A closed-mouth division follows the same neutral face and lip curve.
    // Slightly recessed beneath the lip surfaces; it is not a mouth cavity.
    lip_relief(&mut lips.mesh, character);
    lips.tints = Some(lip_tints(&lips.mesh, character));
    let mut division = if jaw > 0. {
        part("Mouth interior", [0.026, 0.009, 0.012], 0.75)
    } else {
        part("Lip division", lip_color.map(|c| c * 0.64), 0.7)
    };
    if jaw > 0. {
        // The recessed lining spans the genuine front-skin cut. The
        // margins extend beneath the lips to avoid exposed back surfaces.
        division.mesh = facial_ribbon(&patch, 0., half_width, -0.0055, |u| {
            let line = mouth_line(character, mouth_y, height, u);
            [line - mouth_gap(character, height, u) - 0.001, line + 0.001]
        })?;
    } else {
        division.mesh = facial_ribbon(&patch, 0., half_width, 0.00062, |u| {
            let line = mouth_y
                + (0.001 * g(u.abs(), 0.4, 0.35) + crate::smile_curve(character, u)) * height;
            [line - 0.00022, line + 0.00022]
        })?;
    }
    Some([brows, lips, division])
}
fn skin_tints(mesh: &Mesh, c: &Character) -> Vec<[u8; 4]> {
    let height = 1. + 0.10 * morph(c, Morph::Height);
    let leg = 0.08 * morph(c, Morph::LegLength);
    let head = 1. + 0.18 * morph(c, Morph::HeadWidth);
    let shoulder = 1. + 0.13 * morph(c, Morph::ShoulderWidth);
    let hip = 1. + 0.16 * morph(c, Morph::HipWidth);
    mesh.positions
        .iter()
        .map(|p| {
            // Invert the above-pelvis length morph for head-local landmarks.
            let y = (p[1] / height - leg * 1.79 / 0.88) / (1. - leg / 0.88);
            if !(1.53..1.75).contains(&y) {
                // Discrete warm skin regions reflect natural coloration,
                // not baked illumination. Work in bind-space coordinates
                // and invert the same above/below-pelvis length transform.
                let normalized_y = p[1] / height;
                let limb_y = if normalized_y <= 0.91 + leg {
                    normalized_y / (1. + leg / 0.91)
                } else {
                    y
                };
                let x = p[0].abs();
                let warmth = if (0.44..=0.57).contains(&limb_y) {
                    0.85 * g(limb_y, 0.50, 0.038) * g(x / hip, 0.096, 0.045) * g(p[2], 0.055, 0.052)
                } else if (1.025..=1.17).contains(&limb_y) && x > 0.18 {
                    0.80 * g(limb_y, 1.095, 0.047)
                        * g(x / shoulder, 0.258, 0.045)
                        * g(p[2], -0.024, 0.046)
                } else if (0.70..=0.90).contains(&limb_y) && x > 0.25 {
                    0.80 * g(limb_y, 0.815, 0.069) * g(x / shoulder, 0.350, 0.064)
                } else {
                    0.
                };
                return [
                    255,
                    (255. - 12. * warmth).round() as u8,
                    (255. - 20. * warmth).round() as u8,
                    255,
                ];
            }
            let x = p[0].abs() / head;
            let front = g(p[2], 0.080, 0.048);
            let cheek = 0.82 * g(x, 0.048, 0.023) * g(y, 1.630, 0.023) * front;
            let nose = 0.56 * g(x, 0.0, 0.027) * g(y, 1.626, 0.019) * front;
            let ear = 0.73 * g(x, 0.091, 0.023) * g(y, 1.650, 0.028) * g(p[2], -0.014, 0.041);
            let warmth = (cheek + nose + ear).min(1.);
            [
                255,
                (255. - 17. * warmth).round() as u8,
                (255. - 27. * warmth).round() as u8,
                255,
            ]
        })
        .collect()
}
// Fingernail beds follow the original digit atlas. Limit pigment to the
// dorsal faces of the last two phalanx rings; the palmar and tip vertices
// retain their original skin tint. Use exact bind coordinates so the
// shape survives morphs, garment edge subdivision and posing unchanged.
fn nail_tints(mesh: &Mesh, c: &Character, guides: &[crate::body::DigitGuide]) -> Vec<[u8; 4]> {
    let mut colors = skin_tints(mesh, c);
    let mut pigment = BTreeMap::new();
    for guide in guides {
        for (row, warmth) in [(3, 31.), (4, 24.)] {
            let ring = &guide.points[row * guide.ring_len..(row + 1) * guide.ring_len];
            let (lo, hi) = ring
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p[2]), hi.max(p[2]))
                });
            for p in ring {
                let dorsal = ((hi - p[2]) / (hi - lo) * 2. - 1.).clamp(0., 1.);
                let strength = ((dorsal - 0.4) / 0.6).clamp(0., 1.).powi(2);
                pigment.insert(
                    p.map(f32::to_bits),
                    [
                        (strength * warmth).round() as u8,
                        (strength * warmth * 0.78).round() as u8,
                    ],
                );
            }
        }
    }
    let height = 1. + 0.10 * morph(c, Morph::Height);
    let leg = 0.08 * morph(c, Morph::LegLength);
    let ear_y = |y| (y * (1. - leg / 0.88) + leg * 1.79 / 0.88) * height;
    let ear_band = ear_y(1.61)..ear_y(1.69);
    for ((color, p), uv) in colors.iter_mut().zip(&mesh.positions).zip(&mesh.uvs) {
        // The pinna shares the original head's cylindrical atlas. A compact
        // patch of richer cartilage pigmentation follows its conchal bowl,
        // mirrored on both ears and independent of the chosen pose or shape.
        // The height guard excludes body and garment vertices with reused UVs.
        if ear_band.contains(&p[1]) {
            let v = (uv[1] - 0.669) / 0.042;
            let u = (uv[0].min(1. - uv[0]) - (0.2245 - 0.006 * v)) / 0.022;
            let strength = (1. - u * u - v * v).max(0.).powi(2);
            color[0] -= (14. * strength).round() as u8;
            color[1] = color[1]
                .saturating_sub((8. * strength).round() as u8)
                .max(225);
            color[2] = color[2]
                .saturating_sub((2. * strength).round() as u8)
                .max(225);
        }
        if uv[1] == 0.43
            && let Some(&[green, blue]) = pigment.get(&p.map(f32::to_bits))
        {
            color[1] = color[1].saturating_sub(green).max(225);
            color[2] = color[2].saturating_sub(blue).max(225);
        }
    }
    colors
}
// Vermilion has gradual pigment boundaries rather than a flat opaque
// painted polygon. Blend bind-space skin multipliers toward modest upper
// and lower lip tones, reaching the local skin exactly at the outer rim
// and mouth corners. The original closed-mouth division stays distinct.
fn lip_tints(mesh: &Mesh, character: &Character) -> Vec<[u8; 4]> {
    let mut colors = skin_tints(mesh, character);
    let half = colors.len() / 2;
    for (i, (color, &[u, v])) in colors.iter_mut().zip(&mesh.uvs).enumerate() {
        let (outside, tone) = if i < half {
            (v, [0.83, 0.65, 0.68])
        } else {
            (1. - v, [0.87, 0.70, 0.72])
        };
        let pigment = (1. - outside.powi(4)) * (1. - (2. * u - 1.).abs().powi(6));
        for (value, tone) in color[..3].iter_mut().zip(tone) {
            *value = (f32::from(*value) * (1. - pigment * (1. - tone))).round() as u8;
        }
    }
    colors
}
// Subtle periocular shading in the original lid annulus atlas. The
// outermost row retains the exact underlying skin multiplier.
fn lid_tints(mesh: &Mesh, character: &Character) -> Vec<[u8; 4]> {
    let mut colors = skin_tints(mesh, character);
    for ((color, &[u, t]), p) in colors.iter_mut().zip(&mesh.uvs).zip(&mesh.positions) {
        let (s, c) = (TAU * u.rem_euclid(1.)).sin_cos();
        let upper = s.max(0.);
        let margin = (0.13 + 0.12 * upper) * g(t, 0., 0.17);
        let crease = 0.10 * upper * g(t, 0.5, 0.13);
        let shadow = (margin + crease) * (1. - t);
        // At the nose-side canthus, a small warm margin suggests the
        // vascular tear-duct region. Mirror in bind space and fade out
        // before the sampled skin attachment. This is pigment, not a
        // separate tear-duct mesh or additional lighting.
        let medial = (-c * p[0].signum()).max(0.).powi(8) * g(t, 0., 0.25) * (1. - t);
        for (value, (scale, warmth)) in
            color[..3]
                .iter_mut()
                .zip([(0.80, 0.00), (1.00, 0.12), (1.04, 0.16)])
        {
            *value =
                (f32::from(*value) * (1. - scale * shadow) * (1. - warmth * medial)).round() as u8;
        }
    }
    colors
}
// Closed thin nail plates follow actual distal guide triangles instead
// of floating independent ellipsoids. Both rows already carry full
// distal skinning weights; register their slightly offset vertices with
// the same distal joint without altering the existing skin weight map.
fn nail_plates(
    guides: &mut [crate::body::DigitGuide],
    toes: &[[[f32; 3]; 9]],
    skin: &Mesh,
    color: [f32; 3],
) -> (Part, Part) {
    // Reuse the broad underlying cage normals: recomputing normals from
    // the thin edge faces amplifies cross-platform float rounding.
    let normals: BTreeMap<_, _> = skin
        .positions
        .iter()
        .zip(&skin.normals)
        .zip(&skin.uvs)
        .filter(|(_, uv)| uv[1] == 0.43)
        .map(|((p, n), _)| (p.map(f32::to_bits), *n))
        .collect();
    let tone = std::array::from_fn(|i| color[i] * 0.78 + [0.65, 0.38, 0.33][i] * 0.22);
    let mut part = part("Natural fingernail plates", tone, 0.42);
    let mut tints = Vec::with_capacity(guides.len() * 12);
    for guide in guides {
        let n = guide.ring_len;
        let ring = &guide.points[3 * n..4 * n];
        let center = ring
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a[2].total_cmp(&b[2]))
            .expect("authored digit ring")
            .0;
        let offset = part.mesh.positions.len() as u32;
        for height in [-0.00055, 0.00012] {
            for row in 0..2 {
                for col in 0..3 {
                    let mut p = guide.points[(row + 3) * n + (center + n + col - 1) % n];
                    let n = normals[&p.map(f32::to_bits)].map(|v| if height < 0. { v } else { -v });
                    p[2] += height;
                    guide.attachments.push(p);
                    vertex(&mut part.mesh, p, n, [col as f32 * 0.5, row as f32]);
                    tints.push([[239, 226, 227, 255], [255; 4]][row]);
                }
            }
        }
        append_nail_faces(&mut part.mesh, offset, 2);
    }
    part.tints = Some(tints);
    let toe_tone = std::array::from_fn(|i| color[i] * 0.65 + [0.75, 0.52, 0.44][i] * 0.35);
    let mut toe_part = crate::scene::part("Natural toenail plates", toe_tone, 0.42);
    let mut toe_tints = Vec::with_capacity(toes.len() * 18);
    for anchors in toes {
        let offset = toe_part.mesh.positions.len() as u32;
        for height in [0.00045, -0.00010] {
            for (i, &anchor) in anchors.iter().enumerate() {
                let mut p = anchor;
                let n = normals[&p.map(f32::to_bits)].map(|v| if height > 0. { v } else { -v });
                p[1] += height;
                vertex(
                    &mut toe_part.mesh,
                    p,
                    n,
                    [(i % 3) as f32 * 0.5, (i / 3) as f32 * 0.5],
                );
                toe_tints.push([[239, 226, 227, 255], [249, 241, 242, 255], [255; 4]][i / 3]);
            }
        }
        append_nail_faces(&mut toe_part.mesh, offset, 3);
    }
    toe_part.tints = Some(toe_tints);
    (part, toe_part)
}
// Quad strip on the visible surface, reverse winding on the inner
// surface, then close the perimeter. Toe tops face +Y, finger tops -Z.
fn append_nail_faces(mesh: &mut Mesh, offset: u32, rows: u32) {
    let layer = rows * 3;
    for row in 0..rows - 1 {
        for [a, b, c] in [[0, 1, 3], [1, 4, 3], [1, 2, 4], [2, 5, 4]] {
            let [a, b, c] = [a, b, c].map(|i| i + row * 3);
            mesh.indices
                .extend([a, b, c, c + layer, b + layer, a + layer].map(|i| i + offset));
        }
    }
    let perimeter: &[u32] = if rows == 2 {
        &[0, 1, 2, 5, 4, 3]
    } else {
        &[0, 1, 2, 5, 8, 7, 6, 3]
    };
    for (&a, &b) in perimeter.iter().zip(perimeter.iter().cycle().skip(1)) {
        mesh.indices
            .extend([b, a, a + layer, b, a + layer, b + layer].map(|i| i + offset));
    }
}
type BindGeometry = (Scene, Vec<crate::body::DigitGuide>, [[f32; 3]; 2]);
struct LidTarget {
    lids: Mesh,
    lashes: Mesh,
    lower_lashes: Mesh,
}
impl LidTarget {
    fn empty() -> Self {
        Self {
            lids: empty(),
            lashes: empty(),
            lower_lashes: empty(),
        }
    }
    fn mesh<'a>(&'a self, name: &str, base: &'a Mesh) -> &'a Mesh {
        match name {
            "Eyelid skin" => &self.lids,
            "Upper lashes" => &self.lashes,
            "Lower lashes" => &self.lower_lashes,
            _ => base,
        }
    }
}
fn bind_scene(character: &Character) -> Option<BindGeometry> {
    bind_scene_with_lids(character, None)
}
fn bind_scene_with_lids(
    character: &Character,
    mut targets: Option<&mut [LidTarget; 3]>,
) -> Option<BindGeometry> {
    let (skin, mut guides, toes) = crate::body::standing_body_and_digits(character);
    let color = skin_color(character);
    let mut sclera = part("Sclera", [0.91, 0.86, 0.80], 0.25);
    // Linear RGB palette: hazel/brown, blue, grey, green, amber, dark brown.
    const EYES: [[f32; 3]; 6] = [
        [0.22, 0.12, 0.055],
        [0.075, 0.21, 0.37],
        [0.24, 0.27, 0.29],
        [0.13, 0.24, 0.13],
        [0.37, 0.23, 0.065],
        [0.075, 0.034, 0.016],
    ];
    let mut iris = part(
        "Iris",
        EYES[character.appearance(Appearance::Eyes) as usize],
        0.35,
    );
    let mut pupil = part("Pupil", [0.008, 0.006, 0.004], 0.20);
    let mut lids = part("Eyelid skin", color, 0.66);
    let mut lashes = part(
        "Upper lashes",
        crate::hair::brow_color(character).map(|v| v * 0.40),
        0.82,
    );
    let mut lower = part(
        "Lower lashes",
        crate::hair::brow_color(character).map(|v| v * 0.40),
        0.82,
    );
    let reference_y = 1.666;
    let y = body_y(character, vertical_position(character, reference_y));
    let width = 1.0
        + 0.18 * morph(character, Morph::HeadWidth) * g(reference_y, 1.675, 0.108)
        + 0.23 * morph(character, Morph::JawWidth) * g(reference_y, 1.585, 0.035)
        + 0.25 * morph(character, Morph::ShoulderWidth) * g(reference_y, 1.37, 0.053);
    let distance = (0.034 + 0.006 * morph(character, Morph::EyeSpacing)) * width;
    let opening = 1. + 0.20 * morph(character, Morph::EyeOpening);
    let closure = morph(character, Morph::LidClosure);
    let mut centers = [[0.; 3]; 2];
    for (i, sign) in [-1.0, 1.0].into_iter().enumerate() {
        let x = sign * distance;
        let patch = face_patch(&skin, x, y, 0.018, 0.012);
        let z = front_sample(&patch, x, y)?.0 - 0.0101;
        let center = [x, y, z];
        centers[i] = center;
        append(&mut pupil.mesh, globe_band(center, 0.0, 0.25, 3));
        append(&mut iris.mesh, globe_band(center, 0.25, 0.52, 4));
        append(&mut sclera.mesh, globe_band(center, 0.52, PI, 20));
        let lid = eyelid(&patch, center, opening, closure)?;
        append(&mut lashes.mesh, upper_lashes(&lid, sign, closure));
        append(&mut lower.mesh, lower_lashes(&lid, sign, closure));
        append(&mut lids.mesh, lid);
        if let Some(targets) = targets.as_deref_mut() {
            for (target, value) in targets.iter_mut().zip([0., 1., -1.]) {
                let endpoint = eyelid(&patch, center, opening, value)?;
                append(&mut target.lashes, upper_lashes(&endpoint, sign, value));
                append(
                    &mut target.lower_lashes,
                    lower_lashes(&endpoint, sign, value),
                );
                append(&mut target.lids, endpoint);
            }
        }
    }
    let landmarks = face_landmarks(&skin, character, distance, color)?;
    let oral = if morph(character, Morph::JawOpening) > 0. {
        Some(oral_anatomy(&skin, character)?)
    } else {
        None
    };
    let hair = crate::hair::hair_part(&skin, character);
    let (garments, skin) = crate::outfit::outfit_parts(&skin, character);
    let skin = mouth_opening(eye_openings(&skin, distance, y, opening), character);
    let tints = Some(nail_tints(&skin, character, &guides));
    let (plates, toe_plates) = nail_plates(&mut guides, &toes, &skin, color);
    lids.tints = Some(lid_tints(&lids.mesh, character));
    let mut parts = vec![
        Part {
            mesh: skin,
            tints,
            material: Material {
                name: "Skin palette",
                color,
                roughness: 0.66,
            },
        },
        sclera,
        iris,
        pupil,
        lids,
    ];
    parts.extend(landmarks);
    parts.extend(garments);
    parts.push(hair);
    parts.push(lashes);
    parts.push(plates);
    parts.push(toe_plates);
    if let Some(oral) = oral {
        parts.extend(oral);
    }
    parts.push(lower);
    Some((Scene { parts }, guides, centers))
}
pub fn character_scene(character: &Character) -> Option<Scene> {
    let (mut scene, guides, centers) = bind_scene(character)?;
    crate::pose::apply_pose(&mut scene.parts, character, &guides, centers);
    Some(scene)
}

/// Export scene of independently editable material primitives. All names are
/// fixed authored strings, and numeric input is bounded by the engine.
pub fn character_glb(character: &Character) -> Option<Vec<u8>> {
    let scene = character_scene(character)?;
    Some(encode_parts_inner(
        "Formwright connected digit pilot",
        "Original character",
        scene
            .parts
            .iter()
            .map(|p| (&p.mesh, &p.material, p.tints.as_deref()))
            .collect(),
        None,
        None,
        None,
    ))
}
/// Export a thirty-seven-joint skinned character using the neutral bind geometry
/// and the authored joint rotations. Static snapshot export remains separate.
pub fn rigged_character_glb(character: &Character) -> Option<Vec<u8>> {
    let mut rest = formwright_engine::Editor::new(character.clone());
    for joint in formwright_engine::Joint::ALL {
        rest.apply(formwright_engine::Command::SetJoint(joint, 0))
            .expect("neutral joint is in range");
    }
    bind_scene(rest.character()).map(|(scene, guides, centers)| {
        let rig = crate::pose::Rig::new(character, &guides).with_eyes(character, centers);
        encode_parts_inner(
            "Formwright original skeleton",
            "Original rigged character",
            scene
                .parts
                .iter()
                .map(|p| (&p.mesh, &p.material, p.tints.as_deref()))
                .collect(),
            Some(&rig),
            None,
            None,
        )
    })
}
/// Opt-in rig retaining the current shape as its zero-weight base. Each
/// expression target represents an independently authored eyelid endpoint.
pub fn expression_rigged_character_glb(character: &Character) -> Option<Vec<u8>> {
    let mut rest = formwright_engine::Editor::new(character.clone());
    for joint in formwright_engine::Joint::ALL {
        rest.apply(formwright_engine::Command::SetJoint(joint, 0))
            .expect("valid joint reset");
    }
    let mut targets = std::array::from_fn(|_| LidTarget::empty());
    let (scene, guides, centers) = bind_scene_with_lids(rest.character(), Some(&mut targets))?;
    let rig = crate::pose::Rig::new(character, &guides).with_eyes(character, centers);
    encode_expression_rig(&scene, &targets, &rig)
}
fn encode_expression_rig(
    scene: &Scene,
    targets: &[LidTarget],
    rig: &crate::pose::Rig,
) -> Option<Vec<u8>> {
    if !targets
        .iter()
        .all(|target| expression_topology(scene, target))
    {
        return None;
    }
    Some(encode_parts_inner(
        "Formwright original expression rig",
        "Original expression-ready character",
        scene
            .parts
            .iter()
            .map(|p| (&p.mesh, &p.material, p.tints.as_deref()))
            .collect(),
        Some(rig),
        Some(targets),
        None,
    ))
}
fn mesh_topology(a: &Mesh, b: &Mesh) -> bool {
    a.positions.len() == b.positions.len()
        && a.normals.len() == b.normals.len()
        && a.indices == b.indices
        && a.uvs == b.uvs
}
fn expression_topology(base: &Scene, target: &LidTarget) -> bool {
    let lid = base.parts.iter().find(|p| p.material.name == "Eyelid skin");
    let lash = base
        .parts
        .iter()
        .find(|p| p.material.name == "Upper lashes");
    let lower = base
        .parts
        .iter()
        .find(|p| p.material.name == "Lower lashes");
    lid.is_some_and(|p| mesh_topology(&p.mesh, &target.lids))
        && lash.is_some_and(|p| mesh_topology(&p.mesh, &target.lashes))
        && lower.is_some_and(|p| mesh_topology(&p.mesh, &target.lower_lashes))
}
// A missing bufferView represents all-zero deltas under glTF 2.0. This
// preserves the same target count on every primitive without padding the body.
fn expression_accessor(
    base: &[[f32; 3]],
    endpoint: &[[f32; 3]],
    position: bool,
    data: &mut Vec<u8>,
    views: &mut Vec<String>,
    accessors: &mut Vec<String>,
) -> usize {
    let index = accessors.len();
    let mut minimum = [0.; 3];
    let mut maximum = [0.; 3];
    let storage = if base == endpoint {
        String::new()
    } else {
        let view = views.len();
        let offset = data.len();
        minimum = [f32::INFINITY; 3];
        maximum = [f32::NEG_INFINITY; 3];
        for (a, b) in base.iter().zip(endpoint) {
            for j in 0..3 {
                let delta = b[j] - a[j];
                minimum[j] = minimum[j].min(delta);
                maximum[j] = maximum[j].max(delta);
                data.extend(delta.to_le_bytes());
            }
        }
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
            data.len() - offset
        ));
        format!(r#""bufferView":{view},"#)
    };
    let bounds = if position {
        format!(r#","min":{minimum:?},"max":{maximum:?}"#)
    } else {
        String::new()
    };
    accessors.push(format!(
        r#"{{{storage}"componentType":5126,"count":{},"type":"VEC3"{bounds}}}"#,
        base.len()
    ));
    index
}
pub(crate) fn encode_parts<'a>(
    generator: &str,
    name: &str,
    parts: impl IntoIterator<Item = (&'a Mesh, &'a Material)>,
) -> Vec<u8> {
    encode_parts_inner(
        generator,
        name,
        parts.into_iter().map(|(m, mat)| (m, mat, None)).collect(),
        None,
        None,
        None,
    )
}
/// Original unposed cage with the shared skin pigment, for texture baking.
pub fn tinted_body_glb(character: &Character) -> Vec<u8> {
    let (mesh, guides, _) = crate::body::standing_body_and_digits(character);
    let tints = nail_tints(&mesh, character, &guides);
    let material = Material {
        name: "Skin palette",
        color: crate::skin_color(character),
        roughness: 0.66,
    };
    encode_parts_inner(
        "Formwright original tinted body cage",
        "Original tinted rest cage",
        vec![(&mesh, &material, Some(&tints))],
        None,
        None,
        None,
    )
}

type MeshPartRef<'a> = (&'a Mesh, &'a Material, Option<&'a [[u8; 4]]>);

// The cage export is deliberately one authored, stable-topology primitive;
// unlike the render mesh, its eyes/mouth have not been clipped.
pub(crate) fn encode_cage_morph(
    base: &Mesh,
    material: &Material,
    field: Morph,
    targets: &[Mesh; 2],
) -> Option<Vec<u8>> {
    if !targets.iter().all(|target| mesh_topology(base, target)) {
        return None;
    }
    Some(encode_parts_inner(
        "Formwright editable shape cage",
        "Original editable rest cage",
        vec![(base, material, None)],
        None,
        None,
        Some((field, targets)),
    ))
}
type CageTargets<'a> = (Morph, &'a [Mesh; 2]);

fn encode_parts_inner(
    generator: &str,
    name: &str,
    parts: Vec<MeshPartRef<'_>>,
    rig: Option<&crate::pose::Rig>,
    expression_targets: Option<&[LidTarget]>,
    cage_targets: Option<CageTargets<'_>>,
) -> Vec<u8> {
    let mut data = Vec::new();
    let mut views = Vec::new();
    let mut accessors = Vec::new();
    let mut materials = Vec::new();
    let mut primitives = Vec::new();
    for (i, (m, material, tints)) in parts.iter().copied().enumerate() {
        let base = views.len();
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        let offset = data.len();
        for v in &m.positions {
            for j in 0..3 {
                min[j] = min[j].min(v[j]);
                max[j] = max[j].max(v[j]);
                data.extend(v[j].to_le_bytes());
            }
        }
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
            data.len() - offset
        ));
        accessors.push(format!(r#"{{"bufferView":{base},"componentType":5126,"count":{},"type":"VEC3","min":{min:?},"max":{max:?}}}"#,m.positions.len()));
        for (index, values) in [
            (
                base + 1,
                m.normals
                    .iter()
                    .flat_map(|v| v.iter().copied())
                    .collect::<Vec<_>>(),
            ),
            (
                base + 2,
                m.uvs
                    .iter()
                    .flat_map(|v| v.iter().copied())
                    .collect::<Vec<_>>(),
            ),
        ] {
            let offset = data.len();
            for v in values {
                data.extend(v.to_le_bytes());
            }
            views.push(format!(
                r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
                data.len() - offset
            ));
            accessors.push(format!(
                r#"{{"bufferView":{index},"componentType":5126,"count":{},"type":"{}"}}"#,
                m.positions.len(),
                if index == base + 1 { "VEC3" } else { "VEC2" }
            ));
        }
        let offset = data.len();
        for v in &m.indices {
            data.extend(v.to_le_bytes());
        }
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34963}}"#,
            data.len() - offset
        ));
        accessors.push(format!(
            r#"{{"bufferView":{},"componentType":5125,"count":{},"type":"SCALAR"}}"#,
            base + 3,
            m.indices.len()
        ));
        let [r, g, b] = material.color;
        materials.push(format!(r#"{{"name":"{}","pbrMetallicRoughness":{{"baseColorFactor":[{r},{g},{b},1],"metallicFactor":0,"roughnessFactor":{}}}}}"#,material.name,material.roughness));
        let tint = if material.has_vertex_tint() || tints.is_some() {
            let color = views.len();
            let offset = data.len();
            for (i, &uv) in m.uvs.iter().enumerate() {
                data.extend(tints.map_or_else(|| material.vertex_tint(uv), |t| t[i]));
            }
            views.push(format!(
                r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
                data.len() - offset
            ));
            accessors.push(format!(r#"{{"bufferView":{color},"componentType":5121,"normalized":true,"count":{},"type":"VEC4"}}"#,m.positions.len()));
            format!(r#","COLOR_0":{color}"#)
        } else {
            String::new()
        };
        let extra = if let Some(rig) = rig {
            let weights: Vec<_> = m
                .positions
                .iter()
                .zip(&m.normals)
                .map(|(&p, &n)| rig.part_weights(material.name, p, n))
                .collect();
            let joints = views.len();
            let offset = data.len();
            for w in &weights {
                for j in w.joints {
                    data.extend(j.to_le_bytes());
                }
            }
            views.push(format!(
                r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
                data.len() - offset
            ));
            accessors.push(format!(
                r#"{{"bufferView":{joints},"componentType":5123,"count":{},"type":"VEC4"}}"#,
                m.positions.len()
            ));
            let values = views.len();
            let offset = data.len();
            for w in &weights {
                for v in w.values {
                    data.extend(v.to_le_bytes());
                }
            }
            views.push(format!(
                r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{},"target":34962}}"#,
                data.len() - offset
            ));
            accessors.push(format!(
                r#"{{"bufferView":{values},"componentType":5126,"count":{},"type":"VEC4"}}"#,
                m.positions.len()
            ));
            format!(r#","JOINTS_0":{joints},"WEIGHTS_0":{values}"#)
        } else {
            String::new()
        };
        primitives.push(format!(r#"{{"attributes":{{"POSITION":{base},"NORMAL":{},"TEXCOORD_0":{}{tint}{extra}}},"indices":{},"material":{i}}}"#,base+1,base+2,base+3));
    }
    let mut json = String::new();
    if let Some(rig) = rig {
        let inverse = views.len();
        let offset = data.len();
        for i in 0..crate::pose::NAMES.len() {
            for v in rig.inverse_bind(i) {
                data.extend(v.to_le_bytes());
            }
        }
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            data.len() - offset
        ));
        accessors.push(format!(
            r#"{{"bufferView":{inverse},"componentType":5126,"count":{},"type":"MAT4"}}"#,
            crate::pose::NAMES.len()
        ));
        let expression_metadata = if let Some(targets) = expression_targets {
            for (i, (base, material, _)) in parts.iter().copied().enumerate() {
                let mut attributes = Vec::new();
                for target in targets {
                    let endpoint = target.mesh(material.name, base);
                    let p = expression_accessor(
                        &base.positions,
                        &endpoint.positions,
                        true,
                        &mut data,
                        &mut views,
                        &mut accessors,
                    );
                    let n = expression_accessor(
                        &base.normals,
                        &endpoint.normals,
                        false,
                        &mut data,
                        &mut views,
                        &mut accessors,
                    );
                    attributes.push(format!(r#"{{"POSITION":{p},"NORMAL":{n}}}"#));
                }
                primitives[i].pop();
                write!(
                    &mut primitives[i],
                    r#","targets":[{}]}}"#,
                    attributes.join(",")
                )
                .expect("writing to string cannot fail");
            }
            r#","weights":[0,0,0],"extras":{"targetNames":["Eyes open","Eyes closed","Alert"]}"#
        } else {
            ""
        };
        let nodes = (0..crate::pose::NAMES.len())
            .map(|i| rig.node_json(i))
            .collect::<Vec<_>>()
            .join(",");
        let joint_nodes = (1..=crate::pose::NAMES.len())
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        write!(&mut json,r#"{{"asset":{{"version":"2.0","generator":"{generator}"}},"scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"mesh":0,"skin":0,"name":"{name}"}},{nodes}],"skins":[{{"inverseBindMatrices":{inverse},"skeleton":1,"joints":[{joint_nodes}]}}],"meshes":[{{"primitives":[{}]{expression_metadata}}}],"materials":[{}],"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,primitives.join(","),materials.join(","),data.len(),views.join(","),accessors.join(",")).expect("writing to string cannot fail");
    } else {
        let cage_metadata = if let Some((field, targets)) = cage_targets {
            let base = parts[0].0;
            let mut attributes = Vec::new();
            for target in targets {
                let p = expression_accessor(
                    &base.positions,
                    &target.positions,
                    true,
                    &mut data,
                    &mut views,
                    &mut accessors,
                );
                let n = expression_accessor(
                    &base.normals,
                    &target.normals,
                    false,
                    &mut data,
                    &mut views,
                    &mut accessors,
                );
                attributes.push(format!(r#"{{"POSITION":{p},"NORMAL":{n}}}"#));
            }
            primitives[0].pop();
            write!(
                &mut primitives[0],
                r#","targets":[{}]}}"#,
                attributes.join(",")
            )
            .expect("writing to string cannot fail");
            format!(
                r#","weights":[0,0],"extras":{{"targetNames":["{field:?} Minimum","{field:?} Maximum"]}}"#
            )
        } else {
            String::new()
        };
        write!(&mut json,r#"{{"asset":{{"version":"2.0","generator":"{generator}"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"name":"{name}"}}],"meshes":[{{"primitives":[{}]{cage_metadata}}}],"materials":[{}],"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,primitives.join(","),materials.join(","),data.len(),views.join(","),accessors.join(",")).expect("writing to string cannot fail");
    }
    let mut json = json.into_bytes();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut out = Vec::with_capacity(28 + json.len() + data.len());
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(((28 + json.len() + data.len()) as u32).to_le_bytes());
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(json);
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn face_patch_preserves_the_reference_triangle_order() {
        use super::*;
        let mut editor = formwright_engine::Editor::default();
        for height in [-1000, 0, 1000] {
            editor
                .apply(formwright_engine::Command::SetMorph(Morph::Height, height))
                .unwrap();
            let mesh = crate::standing_body(editor.character());
            for (x, y, rx, ry) in [
                (0., 1.62, 0.03, 0.02),
                (-0.034, 1.66, 0.018, 0.012),
                (0.034, 1.69, 0.018, 0.014),
                (0., 0., 0., 0.),
                (3., 3., 0.1, 0.1),
            ] {
                let expected: Vec<_> = mesh
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .filter_map(|tri| {
                        let p = tri.map(|i| mesh.positions[i as usize]);
                        (p.iter().any(|p| p[0] >= x - rx)
                            && p.iter().any(|p| p[0] <= x + rx)
                            && p.iter().any(|p| p[1] >= y - ry)
                            && p.iter().any(|p| p[1] <= y + ry))
                        .then(|| SurfaceTriangle::new(p, tri.map(|i| mesh.normals[i as usize])))
                    })
                    .collect();
                let actual = face_patch(&mesh, x, y, rx, ry);
                assert_eq!(actual.len(), expected.len());
                for (a, b) in actual.iter().zip(expected) {
                    assert_eq!(
                        a.p.map(|p| p.map(f32::to_bits)),
                        b.p.map(|p| p.map(f32::to_bits))
                    );
                    assert_eq!(
                        a.n.map(|n| n.map(f32::to_bits)),
                        b.n.map(|n| n.map(f32::to_bits))
                    );
                    assert_eq!(
                        a.projection.map(f32::to_bits),
                        b.projection.map(f32::to_bits)
                    );
                    assert_eq!(a.bounds.map(f32::to_bits), b.bounds.map(f32::to_bits));
                }
            }
        }
    }

    #[test]
    fn cage_export_rejects_mismatched_topology() {
        use super::*;
        let c = Character::default();
        let base = crate::standing_body(&c);
        let mat = Material {
            name: "Skin palette",
            color: [0.5, 0.4, 0.3],
            roughness: 0.66,
        };
        let mut incompatible = base.clone();
        incompatible.indices.swap(0, 1);
        assert!(
            encode_cage_morph(&base, &mat, Morph::Height, &[base.clone(), incompatible]).is_none()
        );
        let valid =
            encode_cage_morph(&base, &mat, Morph::Height, &[base.clone(), base.clone()]).unwrap();
        assert!(valid.starts_with(b"glTF"));
        assert!(crate::body_glb(&c).starts_with(b"glTF"));
    }

    #[test]
    fn expression_export_refuses_any_topology_mismatch() {
        use super::*;
        let c = Character::default();
        let mut targets = std::array::from_fn(|_| LidTarget::empty());
        let (base, guides, centers) = bind_scene_with_lids(&c, Some(&mut targets)).unwrap();
        let rig = crate::pose::Rig::new(&c, &guides).with_eyes(&c, centers);
        assert!(encode_expression_rig(&base, &targets, &rig).is_some());
        assert!(expression_rigged_character_glb(&c).is_some());
        for field in 0..6 {
            let mut target = LidTarget {
                lids: targets[0].lids.clone(),
                lashes: targets[0].lashes.clone(),
                lower_lashes: targets[0].lower_lashes.clone(),
            };
            match field {
                0 => {
                    target.lids.positions.pop();
                }
                1 => {
                    target.lids.normals.pop();
                }
                2 => {
                    target.lids.indices.pop();
                }
                3 => target.lids.uvs[0][0] += 0.1,
                4 => {
                    target.lashes.positions.pop();
                }
                _ => {
                    target.lower_lashes.positions.pop();
                }
            }
            assert!(encode_expression_rig(&base, &[target], &rig).is_none());
        }
        let mut missing_lids = base.clone();
        missing_lids
            .parts
            .retain(|p| p.material.name != "Eyelid skin");
        assert!(!expression_topology(&missing_lids, &targets[0]));
        let mut missing_lashes = base.clone();
        missing_lashes
            .parts
            .retain(|p| p.material.name != "Upper lashes");
        assert!(!expression_topology(&missing_lashes, &targets[0]));
        let mut missing_lower = base.clone();
        missing_lower
            .parts
            .retain(|p| p.material.name != "Lower lashes");
        assert!(!expression_topology(&missing_lower, &targets[0]));
    }
    use super::*;
    include!("../tests/private/sampler_equivalence.rs");
    #[test]
    fn surface_sampler_ignores_degenerate_projection_and_picks_front() {
        let tri = |p| SurfaceTriangle::new(p, [[0., 0., 1.]; 3]);
        let degenerate = tri([[0., 0., 5.], [1., 0., 5.], [2., 0., 5.]]);
        let back = tri([[0., 0., -1.], [1., 0., -1.], [0., 1., -1.]]);
        let front = tri([[0., 0., 2.], [1., 0., 2.], [0., 1., 2.]]);
        assert_eq!(
            front_sample(&[degenerate, back, front], 0.2, 0.2),
            Some((2., [0., 0., 1.]))
        );
        assert_eq!(front_sample(&[degenerate, front], 2., 2.), None);
    }
    #[test]
    fn scene_construction_uses_sampler_in_same_instrumented_binary() {
        let scene = character_scene(&Character::default()).unwrap();
        assert_eq!(scene.parts.len(), 15);
        assert_eq!(scene.parts[11].material.name, "Upper lashes");
        assert_eq!(scene.parts[12].material.name, "Natural fingernail plates");
        assert_eq!(scene.parts[13].material.name, "Natural toenail plates");
        assert_eq!(scene.parts[14].material.name, "Lower lashes");
    }
    #[test]
    fn opened_and_pressed_mouth_construct_in_instrumented_binary() {
        let mut editor = formwright_engine::Editor::default();
        for value in [-1000, 1000] {
            editor
                .apply(formwright_engine::Command::SetMorph(
                    Morph::JawOpening,
                    value,
                ))
                .unwrap();
            let scene = character_scene(editor.character()).unwrap();
            assert_eq!(scene.parts.len(), if value > 0 { 19 } else { 15 });
            assert_eq!(
                scene.parts[7].material.name,
                if value > 0 {
                    "Mouth interior"
                } else {
                    "Lip division"
                }
            );
            assert!(character_glb(editor.character()).is_some());
        }
    }
    #[test]
    fn missing_skin_surface_refuses_lid_construction() {
        assert!(eyelid(&[], [0., 0., 0.], 1., 0.).is_none());
    }
    #[test]
    fn missing_landmark_surface_fails_without_partial_geometry() {
        let c = Character::default();
        assert!(facial_ribbon(&[], 0., 0.01, 0.001, |_| [0., 0.01]).is_none());
        let mut skin = empty();
        assert!(face_landmarks(&skin, &c, 0.034, [0.5; 3]).is_none());
        fn patch(mesh: &mut Mesh, lo: f32, hi: f32) {
            let base = mesh.positions.len() as u32;
            for p in [
                [-0.1, lo, 0.08],
                [0.1, lo, 0.08],
                [-0.1, hi, 0.08],
                [0.1, hi, 0.08],
            ] {
                vertex(mesh, p, [0., 0., 1.], [0., 0.]);
            }
            mesh.indices
                .extend([base, base + 1, base + 2, base + 1, base + 3, base + 2]);
        }
        patch(&mut skin, 1.66, 1.71);
        assert!(face_landmarks(&skin, &c, 0.034, [0.5; 3]).is_none());
        let mouth = vertical_position(&c, 1.596);
        patch(&mut skin, mouth + 0.0001, mouth + 0.012);
        assert!(face_landmarks(&skin, &c, 0.034, [0.5; 3]).is_none());
        // Upper and lower surfaces exist, but an artificial gap at the
        // mouth division must not produce a floating colored ribbon.
        let mut split_skin = empty();
        patch(&mut split_skin, 1.66, 1.71);
        for j in 0..32 {
            let u0 = j as f32 / 32. * 2. - 1.;
            let u1 = (j + 1) as f32 / 32. * 2. - 1.;
            let line = |u: f32| mouth + 0.001 * g(u.abs(), 0.4, 0.35);
            for upper in [false, true] {
                let bound = |u: f32| {
                    if upper {
                        [line(u) + 0.00022, mouth + 0.012]
                    } else {
                        [mouth - 0.012, line(u) - 0.00022]
                    }
                };
                let [lo0, hi0] = bound(u0);
                let [lo1, hi1] = bound(u1);
                let base = split_skin.positions.len() as u32;
                for p in [
                    [0.028 * u0, lo0, 0.08],
                    [0.028 * u1, lo1, 0.08],
                    [0.028 * u0, hi0, 0.08],
                    [0.028 * u1, hi1, 0.08],
                ] {
                    vertex(&mut split_skin, p, [0., 0., 1.], [0., 0.]);
                }
                split_skin
                    .indices
                    .extend([base, base + 1, base + 2, base + 1, base + 3, base + 2]);
            }
        }
        assert!(face_landmarks(&split_skin, &c, 0.034, [0.5; 3]).is_none());
        let mut editor = formwright_engine::Editor::default();
        editor
            .apply(formwright_engine::Command::SetMorph(
                Morph::JawOpening,
                1000,
            ))
            .unwrap();
        let open = editor.character();
        let mut split_open = empty();
        patch(&mut split_open, 1.66, 1.71);
        for j in 0..32 {
            let u0 = j as f32 / 32. * 2. - 1.;
            let u1 = (j + 1) as f32 / 32. * 2. - 1.;
            let line = |u| mouth_line(open, mouth, 1., u);
            for upper in [false, true] {
                let bound = |u| {
                    let gap = mouth_gap(open, 1., u);
                    let overlap = (gap * 0.20).min(0.00125);
                    if upper {
                        [line(u) + 0.00022 - overlap - 0.0002, mouth + 0.012]
                    } else {
                        [mouth - 0.035, line(u) - gap - 0.00022 + overlap + 0.0002]
                    }
                };
                let [lo0, hi0] = bound(u0);
                let [lo1, hi1] = bound(u1);
                let base = split_open.positions.len() as u32;
                for p in [
                    [0.028 * u0, lo0, 0.08],
                    [0.028 * u1, lo1, 0.08],
                    [0.028 * u0, hi0, 0.08],
                    [0.028 * u1, hi1, 0.08],
                ] {
                    vertex(&mut split_open, p, [0., 0., 1.], [0., 0.]);
                }
                split_open
                    .indices
                    .extend([base, base + 1, base + 2, base + 1, base + 3, base + 2]);
            }
        }
        assert!(face_landmarks(&split_open, open, 0.034, [0.5; 3]).is_none());
    }
}
