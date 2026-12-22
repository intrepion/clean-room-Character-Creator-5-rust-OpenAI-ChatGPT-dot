use formwright_geometry::Mesh;

/// Independently find an interpolated edge anchor on the offset body mesh.
pub fn clipped_anchor(mesh: &Mesh, point: [f32; 3], clearance: f32) -> Option<(usize, usize, f32)> {
    let offset = |i: usize| {
        std::array::from_fn::<_, 3, _>(|j| mesh.positions[i][j] + mesh.normals[i][j] * clearance)
    };
    for tri in mesh.indices.as_chunks::<3>().0 {
        for j in 0..3 {
            let a = tri[j] as usize;
            let b = tri[(j + 1) % 3] as usize;
            let p = offset(a);
            let q = offset(b);
            let d = std::array::from_fn::<_, 3, _>(|k| q[k] - p[k]);
            let den = d.iter().map(|x| x * x).sum::<f32>();
            if den <= 1e-12 {
                continue;
            }
            let t = (0..3).map(|k| (point[k] - p[k]) * d[k]).sum::<f32>() / den;
            if !(0. ..=1.).contains(&t) {
                continue;
            }
            let error = (0..3)
                .map(|k| (point[k] - p[k] - t * d[k]).powi(2))
                .sum::<f32>();
            if error < 4e-12 {
                return Some((a, b, t));
            }
        }
    }
    None
}
