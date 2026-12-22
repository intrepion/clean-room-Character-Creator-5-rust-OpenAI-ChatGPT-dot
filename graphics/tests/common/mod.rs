use formwright_geometry::Mesh;
use std::collections::{BTreeMap, BTreeSet};

struct Edge {
    a: usize,
    b: usize,
    p: [f32; 3],
    q: [f32; 3],
}
/// Independent spatial index of offset body edges for clipped-vertex checks.
/// Bucket by vertical coordinate only, preserving the exact geometric test.
pub struct AnchorEdges {
    bins: BTreeMap<i32, Vec<Edge>>,
}
fn bin(y: f32) -> i32 {
    (50. * y).floor() as i32
}
impl AnchorEdges {
    pub fn new(mesh: &Mesh, clearance: f32) -> Self {
        let offset = |i: usize| {
            std::array::from_fn::<_, 3, _>(|j| {
                mesh.positions[i][j] + mesh.normals[i][j] * clearance
            })
        };
        let mut bins = BTreeMap::<i32, Vec<Edge>>::new();
        let mut seen = BTreeSet::new();
        for tri in mesh.indices.as_chunks::<3>().0 {
            for j in 0..3 {
                let (a, b) = (tri[j] as usize, tri[(j + 1) % 3] as usize);
                let (a, b) = (a.min(b), a.max(b));
                if !seen.insert((a, b)) {
                    continue;
                }
                let p = offset(a);
                let q = offset(b);
                for k in bin(p[1].min(q[1]) - 0.000002)..=bin(p[1].max(q[1]) + 0.000002) {
                    bins.entry(k).or_default().push(Edge { a, b, p, q });
                }
            }
        }
        Self { bins }
    }
    pub fn find(&self, point: [f32; 3]) -> Option<(usize, usize, f32)> {
        for &Edge { a, b, p, q } in self.bins.get(&bin(point[1]))? {
            if (0..3).any(|k| {
                point[k] < p[k].min(q[k]) - 0.000002 || point[k] > p[k].max(q[k]) + 0.000002
            }) {
                continue;
            }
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
        None
    }
}
