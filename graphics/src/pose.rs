//! Bounded static posing of all sampled scene parts in the same coordinate
//! space. This is not a weighted skeleton or skinned GLB yet.
use crate::{Part, add, morph, sub};
use formwright_engine::{Character, Joint, Morph};
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn around_x(p: [f32; 3], a: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]]
}
fn around_y(p: [f32; 3], a: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    [c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2]]
}
fn around_z(p: [f32; 3], a: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]
}
fn angle(c: &Character, j: Joint) -> f32 {
    (f32::from(c.joint(j)) * 0.1).to_radians()
}
fn body_y(y: f32, height: f32, leg: f32) -> f32 {
    (y + leg * (1.79 - y).max(0.) / (1.79 - 0.91)) * height
}
struct Pose {
    yaw: f32,
    raise: [f32; 2],
    bend: [f32; 2],
    height: f32,
    leg: f32,
    shoulder: f32,
    hip: f32,
}
impl Pose {
    fn new(c: &Character) -> Self {
        Self {
            yaw: angle(c, Joint::HeadYaw),
            raise: [
                angle(c, Joint::LeftArmRaise),
                angle(c, Joint::RightArmRaise),
            ],
            bend: [
                angle(c, Joint::LeftElbowBend),
                angle(c, Joint::RightElbowBend),
            ],
            height: 1. + 0.10 * morph(c, Morph::Height),
            leg: 0.08 * morph(c, Morph::LegLength),
            shoulder: 1. + 0.13 * morph(c, Morph::ShoulderWidth),
            hip: 1. + 0.16 * morph(c, Morph::HipWidth),
        }
    }
    fn y(&self, y: f32) -> f32 {
        body_y(y, self.height, self.leg)
    }
    fn transform(&self, p: &mut [f32; 3], n: &mut [f32; 3], source: [f32; 3]) {
        let side = usize::from(p[0] >= 0.);
        let sign = if side == 0 { -1. } else { 1. };
        let neck = smooth((source[1] - self.y(1.47)) / (self.y(1.54) - self.y(1.47)));
        if self.yaw != 0. && neck > 0. {
            let pivot = [0., self.y(1.48), -0.010];
            let a = self.yaw * neck;
            *p = add(pivot, around_y(sub(*p, pivot), a));
            *n = around_y(*n, a);
        }
        // Spatial blend connects the shoulder with the torso, then becomes
        // rigid at distal upper arm. It excludes hips, legs and the head.
        let upper = smooth((source[1] - self.y(1.0)) / (self.y(1.14) - self.y(1.0)));
        let edge = (0.15 * self.shoulder) * upper + (0.20 * self.hip) * (1. - upper);
        let weight = smooth((source[0].abs() - edge) / (0.042 * self.shoulder))
            * smooth((self.y(1.50) - source[1]) / (self.y(1.50) - self.y(1.39)))
            * smooth((source[1] - 0.55 * self.height) / (0.18 * self.height));
        if weight > 0. {
            let bend = self.bend[side]
                * weight
                * smooth((self.y(1.13) - source[1]) / (self.y(1.13) - self.y(1.04)));
            if bend != 0. {
                let pivot = [sign * 0.258 * self.shoulder, self.y(1.095), 0.];
                *p = add(pivot, around_x(sub(*p, pivot), -bend));
                *n = around_x(*n, -bend);
            }
            let raise = sign * self.raise[side] * weight;
            if raise != 0. {
                let pivot = [sign * 0.174 * self.shoulder, self.y(1.309), 0.];
                *p = add(pivot, around_z(sub(*p, pivot), raise));
                *n = around_z(*n, raise);
            }
        }
    }
}
pub(crate) fn apply_pose(parts: &mut [Part], c: &Character) {
    if Joint::ALL.into_iter().all(|j| c.joint(j) == 0) {
        return;
    }
    let pose = Pose::new(c);
    for part in parts {
        // Fitted shells share the underlying skin anchor, not its offset.
        // Apply exactly the same local rotations to each offset vertex.
        let clearance = match part.material.name {
            "Fitted top" => 0.008,
            "Fitted bottoms" => 0.004,
            _ => 0.,
        };
        for (p, n) in part.mesh.positions.iter_mut().zip(&mut part.mesh.normals) {
            let source = std::array::from_fn(|i| p[i] - n[i] * clearance);
            pose.transform(p, n, source);
        }
    }
}
