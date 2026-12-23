// Frozen scalar reference; preserve exact floating-point operation order.
fn legacy_sample(patch: &[SurfaceTriangle], x: f32, y: f32) -> Option<(f32, [f32; 3])> {
    let mut best: Option<(f32, [f32; 3])> = None;
    for &SurfaceTriangle {
        p: [a, b, c], n, ..
    } in patch
    {
        let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
        let (vx, vy) = (c[0] - a[0], c[1] - a[1]);
        let det = ux * vy - uy * vx;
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

#[test]
fn prepared_sampler_matches_scalar_at_edges_and_morphed_face_grid() {
    use formwright_engine::{Command, Editor};
    let to_bits =
        |value: Option<(f32, [f32; 3])>| value.map(|(z, n)| (z.to_bits(), n.map(f32::to_bits)));
    let tri = |p| SurfaceTriangle::new(p, [[0., 0., 1.], [0., 0.3, 0.954], [0.2, 0., 0.980]]);
    let synthetic = [
        tri([[0., 0., 1.], [1., 0., 2.], [0., 1., 3.]]),
        tri([[0., 0., 4.], [1., 1e-8, 4.], [0.5, 1e-8, 4.]]),
        tri([[0., 0., 5.], [1., 1., 5.], [2., 2., 5.]]),
    ];
    for x in [-0.001, -0.000009, 0., 0.5, 1., 1.000009, 1.001] {
        for y in [-0.001, -0.000009, 0., 1e-8, 0.5, 1., 1.000009] {
            assert_eq!(
                to_bits(front_sample(&synthetic, x, y)),
                to_bits(legacy_sample(&synthetic, x, y))
            );
        }
    }
    for sign in [0, -1, 1] {
        let mut editor = Editor::default();
        for (i, field) in Morph::ALL.into_iter().enumerate() {
            editor
                .apply(Command::SetMorph(
                    field,
                    sign * if i % 2 == 0 { 900 } else { -900 },
                ))
                .unwrap();
        }
        let c = editor.character();
        let mesh = crate::standing_body(c);
        let centre_y = body_y(c, vertical_position(c, 1.650));
        for x in [-0.043, 0., 0.043] {
            let patch = face_patch(&mesh, x, centre_y, 0.025, 0.060);
            for j in 0..=24 {
                for k in 0..=24 {
                    let px = x - 0.025 + 0.050 * j as f32 / 24.;
                    let py = centre_y - 0.060 + 0.120 * k as f32 / 24.;
                    assert_eq!(
                        to_bits(front_sample(&patch, px, py)),
                        to_bits(legacy_sample(&patch, px, py)),
                        "morph sign {sign}, x {px} y {py}"
                    );
                }
            }
        }
    }
}
