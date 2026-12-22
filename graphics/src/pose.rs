//! Original eleven-joint hierarchy and linear blend skinning metadata.
//! The neutral scene is the bind shape. All joint translations are in metres.
use crate::{add, morph, sub, unit};
use formwright_engine::{Character, Joint, Morph};
pub(crate) const NAMES: [&str; 11] = [
    "Root",
    "Head",
    "Left shoulder",
    "Left elbow",
    "Right shoulder",
    "Right elbow",
    "Spine",
    "Left hip",
    "Left knee",
    "Right hip",
    "Right knee",
];
const PARENT: [usize; 11] = [0, 6, 6, 2, 6, 4, 0, 0, 7, 0, 9];
#[derive(Clone, Copy)]
pub(crate) struct Weights {
    pub joints: [u16; 4],
    pub values: [f32; 4],
}
pub(crate) struct Rig {
    pub pivots: [[f32; 3]; 11],
    pub rotations: [[f32; 4]; 11],
    height: f32,
    leg: f32,
    shoulder: f32,
    hip: f32,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn y(value: f32, height: f32, leg: f32) -> f32 {
    let blend = if value <= 0.91 {
        value / 0.91
    } else {
        (1.79 - value).max(0.) / (1.79 - 0.91)
    };
    (value + leg * blend) * height
}
fn quaternion(axis: usize, angle: f32) -> [f32; 4] {
    let (s, c) = (angle * 0.5).sin_cos();
    let mut q = [0., 0., 0., c];
    q[axis] = s;
    q
}
fn radians(c: &Character, j: Joint) -> f32 {
    (f32::from(c.joint(j)) * 0.1).to_radians()
}
impl Rig {
    pub fn new(c: &Character) -> Self {
        let height = 1. + 0.10 * morph(c, Morph::Height);
        let leg = 0.08 * morph(c, Morph::LegLength);
        let shoulder = 1. + 0.13 * morph(c, Morph::ShoulderWidth);
        let hip = 1. + 0.16 * morph(c, Morph::HipWidth);
        let pivots = [
            [0., 0., 0.],
            [0., y(1.48, height, leg), -0.010],
            [-0.174 * shoulder, y(1.309, height, leg), 0.],
            [-0.258 * shoulder, y(1.095, height, leg), 0.],
            [0.174 * shoulder, y(1.309, height, leg), 0.],
            [0.258 * shoulder, y(1.095, height, leg), 0.],
            [0., y(1.045, height, leg), -0.008],
            [-0.086 * hip, y(0.91, height, leg), -0.007],
            [-0.096 * hip, y(0.56, height, leg), 0.012],
            [0.086 * hip, y(0.91, height, leg), -0.007],
            [0.096 * hip, y(0.56, height, leg), 0.012],
        ];
        let rotations = [
            [0., 0., 0., 1.],
            quaternion(1, radians(c, Joint::HeadYaw)),
            quaternion(2, -radians(c, Joint::LeftArmRaise)),
            quaternion(0, -radians(c, Joint::LeftElbowBend)),
            quaternion(2, radians(c, Joint::RightArmRaise)),
            quaternion(0, -radians(c, Joint::RightElbowBend)),
            quaternion(1, radians(c, Joint::SpineYaw)),
            quaternion(0, -radians(c, Joint::LeftHipFlex)),
            quaternion(0, radians(c, Joint::LeftKneeBend)),
            quaternion(0, -radians(c, Joint::RightHipFlex)),
            quaternion(0, radians(c, Joint::RightKneeBend)),
        ];
        Self {
            pivots,
            rotations,
            height,
            leg,
            shoulder,
            hip,
        }
    }
    fn y(&self, v: f32) -> f32 {
        y(v, self.height, self.leg)
    }
    pub fn weights(&self, source: [f32; 3]) -> Weights {
        let left = source[0] < 0.;
        let arm_joint = if left { 2 } else { 4 };
        let neck = smooth((source[1] - self.y(1.47)) / (self.y(1.54) - self.y(1.47)));
        let upper = smooth((source[1] - self.y(1.0)) / (self.y(1.14) - self.y(1.0)));
        let edge = (0.15 * self.shoulder) * upper + (0.20 * self.hip) * (1. - upper);
        let arm = (1. - neck)
            * smooth((source[0].abs() - edge) / (0.042 * self.shoulder))
            * smooth((self.y(1.50) - source[1]) / (self.y(1.50) - self.y(1.39)))
            * smooth((source[1] - 0.55 * self.height) / (0.18 * self.height));
        let elbow = arm * smooth((self.y(1.13) - source[1]) / (self.y(1.13) - self.y(1.04)));
        // The leg lane fades below the pelvis, and stays laterally inside
        // the hips. It cannot capture the hanging hands beside the legs.
        let lower = smooth((self.y(0.97) - source[1]) / (self.y(0.97) - self.y(0.84)))
            * smooth((0.245 * self.hip - source[0].abs()) / (0.045 * self.hip));
        let spine = smooth((source[1] - self.y(1.0)) / (self.y(1.20) - self.y(1.0)));
        let (ids, values) = if lower > 0. {
            let hip = if left { 7 } else { 9 };
            let knee = lower * smooth((self.y(0.60) - source[1]) / (self.y(0.60) - self.y(0.51)));
            ([0, hip, hip + 1, 0], [1. - lower, lower - knee, knee, 0.])
        } else if neck > 0. {
            (
                [0, 6, 1, 0],
                [(1. - neck) * (1. - spine), (1. - neck) * spine, neck, 0.],
            )
        } else {
            (
                [0, 6, arm_joint, arm_joint + 1],
                [
                    (1. - arm) * (1. - spine),
                    (1. - arm) * spine,
                    arm - elbow,
                    elbow,
                ],
            )
        };
        // glTF reserves the zero influence lane for joint index zero.
        // Nonzero joint IDs with zero weights trigger validator warnings.
        let joints = std::array::from_fn(|i| if values[i] == 0. { 0 } else { ids[i] });
        Weights { joints, values }
    }
    pub fn local_translation(&self, index: usize) -> [f32; 3] {
        sub(self.pivots[index], self.pivots[PARENT[index]])
    }
    pub fn inverse_bind(&self, index: usize) -> [f32; 16] {
        let [x, y, z] = self.pivots[index];
        [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -x, -y, -z, 1.,
        ]
    }
    pub fn node_json(&self, index: usize) -> String {
        let child = match index {
            0 => ",\"children\":[7,8,10]",
            6 => ",\"children\":[2,3,5]",
            7 => ",\"children\":[9]",
            9 => ",\"children\":[11]",
            2 => ",\"children\":[4]",
            4 => ",\"children\":[6]",
            _ => "",
        };
        format!(
            r#"{{"name":"{}","translation":{:?},"rotation":{:?}{child}}}"#,
            NAMES[index],
            self.local_translation(index),
            self.rotations[index]
        )
    }
}
pub(crate) fn anchor(name: &str, p: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    let clearance = match name {
        "Fitted top" => 0.008,
        "Fitted bottoms" => 0.004,
        _ => 0.,
    };
    std::array::from_fn(|i| p[i] - n[i] * clearance)
}
// Rotate a vector by a unit quaternion, and apply each ancestor around its
// bind-space pivot. Child rotation comes first, then the parent's rotation.
fn rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let axis = [q[0], q[1], q[2]];
    let t = crate::cross(axis, v).map(|x| 2. * x);
    add(v, add(t.map(|x| x * q[3]), crate::cross(axis, t)))
}
impl Rig {
    pub fn skin(&self, p: [f32; 3], n: [f32; 3], weights: Weights) -> ([f32; 3], [f32; 3]) {
        // Exact unchanged geometry outside active joints, including the
        // opposite arm and lower body in a one-sided pose.
        let active = |joint: u16| {
            let mut id = joint as usize;
            while id != 0 {
                if self.rotations[id] != [0., 0., 0., 1.] {
                    return true;
                }
                id = PARENT[id];
            }
            false
        };
        if weights
            .joints
            .into_iter()
            .zip(weights.values)
            .all(|(j, w)| w <= 0. || !active(j))
        {
            return (p, n);
        }
        let mut pos = [0.; 3];
        let mut normal = [0.; 3];
        for (joint, w) in weights.joints.into_iter().zip(weights.values) {
            if w <= 0. {
                continue;
            }
            let mut id = joint as usize;
            let (mut a, mut b) = (p, n);
            while id != 0 {
                if self.rotations[id] != [0., 0., 0., 1.] {
                    a = add(
                        self.pivots[id],
                        rotate(self.rotations[id], sub(a, self.pivots[id])),
                    );
                    b = rotate(self.rotations[id], b);
                }
                id = PARENT[id];
            }
            pos = add(pos, a.map(|x| x * w));
            normal = add(normal, b.map(|x| x * w));
        }
        (pos, unit(normal))
    }
}

/// Display and static export use the exact same linear skinning metadata as
/// the rigged GLB. Neutral pose bypasses all transformations.
pub(crate) fn apply_pose(parts: &mut [crate::Part], c: &Character) {
    if Joint::ALL.into_iter().all(|j| c.joint(j) == 0) {
        return;
    }
    let rig = Rig::new(c);
    for part in parts {
        for (p, n) in part.mesh.positions.iter_mut().zip(&mut part.mesh.normals) {
            let weights = rig.weights(anchor(part.material.name, *p, *n));
            (*p, *n) = rig.skin(*p, *n, weights);
        }
    }
}
