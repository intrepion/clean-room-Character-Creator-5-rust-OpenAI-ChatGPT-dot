//! Original thirty-seven-joint hierarchy and linear blend skinning metadata.
//! The neutral scene is the bind shape. All joint translations are in metres.
use crate::{add, morph, sub, unit};
use formwright_engine::{Character, Joint, Morph};
use std::collections::BTreeMap;
pub(crate) const NAMES: [&str; 37] = [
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
    "Left wrist",
    "Right wrist",
    "Left ankle",
    "Right ankle",
    "Left thumb base",
    "Left thumb tip",
    "Left little base",
    "Left little tip",
    "Left ring base",
    "Left ring tip",
    "Left middle base",
    "Left middle tip",
    "Left index base",
    "Left index tip",
    "Right thumb base",
    "Right thumb tip",
    "Right little base",
    "Right little tip",
    "Right ring base",
    "Right ring tip",
    "Right middle base",
    "Right middle tip",
    "Right index base",
    "Right index tip",
    "Left eye",
    "Right eye",
];
const PARENT: [usize; 37] = [
    0, 6, 6, 2, 6, 4, 0, 0, 7, 0, 9, 3, 5, 8, 10, 11, 15, 11, 17, 11, 19, 11, 21, 11, 23, 12, 25,
    12, 27, 12, 29, 12, 31, 12, 33, 1, 1,
];
#[derive(Clone, Copy)]
pub(crate) struct Weights {
    pub joints: [u16; 4],
    pub values: [f32; 4],
}
pub(crate) struct Rig {
    pub pivots: [[f32; 3]; 37],
    pub rotations: [[f32; 4]; 37],
    height: f32,
    leg: f32,
    shoulder: f32,
    hip: f32,
    arm_length: f32,
    digits: BTreeMap<[u32; 3], Weights>,
    digit_bounds: [f32; 2],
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
fn spine_quaternion(yaw: f32, bend: f32) -> [f32; 4] {
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sx, cx) = (bend * 0.5).sin_cos();
    [cy * sx, sy * cx, -sy * sx, cy * cx]
}
// Compose the head's local z roll before pitch and yaw. The zero-roll
// branch returns the original quaternion exactly, preserving V1–V23 exports.
fn head_rotation(c: &Character) -> [f32; 4] {
    let q = if c.joint(Joint::HeadPitch) == 0 {
        quaternion(1, radians(c, Joint::HeadYaw))
    } else {
        spine_quaternion(radians(c, Joint::HeadYaw), radians(c, Joint::HeadPitch))
    };
    if c.joint(Joint::HeadRoll) == 0 {
        return q;
    }
    let [x, y, z, w] = q;
    let (s, c) = (0.5 * radians(c, Joint::HeadRoll)).sin_cos();
    [x * c + y * s, y * c - x * s, z * c + w * s, w * c - z * s]
}
// The wrist inherits the elbow bend. Its twist is about the actual
// morphed forearm axis; existing wrist weights taper it into the forearm.
// Positive values reflect anatomically because the rotation axis is axial.
fn wrist_rotation(flex: f32, twist: f32, elbow: [f32; 3], wrist: [f32; 3], sign: f32) -> [f32; 4] {
    if twist == 0. {
        return quaternion(0, -flex);
    }
    let axis = unit(sub(wrist, elbow)).map(|v| sign * v);
    let (s, c) = (twist * 0.5).sin_cos();
    let [x, y, z] = axis.map(|v| v * s);
    let (sf, cf) = (-flex * 0.5).sin_cos();
    // Apply flex in the hand's local plane, then twist that plane.
    [
        x * cf + c * sf,
        y * cf + z * sf,
        z * cf - y * sf,
        c * cf - x * sf,
    ]
}
// Lift the leg in its sagittal plane, then open that plane about
// the hip's mirrored frontal-plane axis. Zero spread preserves v18.
fn hip_rotation(flex: f32, abduction: f32) -> [f32; 4] {
    if abduction == 0. {
        return quaternion(0, -flex);
    }
    let (sx, cx) = (-flex * 0.5).sin_cos();
    let (sz, cz) = (abduction * 0.5).sin_cos();
    [cz * sx, sz * sx, sz * cx, cz * cx]
}
fn radians(c: &Character, j: Joint) -> f32 {
    (f32::from(c.joint(j)) * 0.1).to_radians()
}
fn body_scale(c: &Character) -> [f32; 5] {
    let height = 1. + 0.10 * morph(c, Morph::Height);
    let leg = 0.08 * morph(c, Morph::LegLength);
    let shoulder = 1. + 0.13 * morph(c, Morph::ShoulderWidth);
    let hip = 1. + 0.16 * morph(c, Morph::HipWidth);
    let arm_length = morph(c, Morph::ArmLength);
    [height, leg, shoulder, hip, arm_length]
}
fn body_pivots([height, leg, shoulder, hip, arm_length]: [f32; 5]) -> [[f32; 3]; 15] {
    let arm_pivot = |x: f32, v: f32| {
        let [dx, dy] = crate::body::arm_length_offset(v, arm_length);
        [
            x.signum() * (x.abs() + dx) * shoulder,
            y(v + dy, height, leg),
            0.,
        ]
    };
    [
        [0., 0., 0.],
        [0., y(1.48, height, leg), -0.010],
        arm_pivot(-0.174, 1.309),
        arm_pivot(-0.258, 1.095),
        arm_pivot(0.174, 1.309),
        arm_pivot(0.258, 1.095),
        [0., y(1.045, height, leg), -0.008],
        [-0.086 * hip, y(0.91, height, leg), -0.007],
        [-0.096 * hip, y(0.56, height, leg), 0.012],
        [0.086 * hip, y(0.91, height, leg), -0.007],
        [0.096 * hip, y(0.56, height, leg), 0.012],
        arm_pivot(-0.326, 0.915),
        arm_pivot(0.326, 0.915),
        [-0.102 * hip, y(0.095, height, leg), 0.009],
        [0.102 * hip, y(0.095, height, leg), 0.009],
    ]
}
/// Rest-rig distances in rounded millimetres, independent of pose and
/// appearance. Order: shoulder breadth, hip breadth, arm chain, leg chain.
/// These joint distances are not exterior body or tailoring measurements.
pub fn rig_dimensions_mm(character: &Character) -> [u32; 4] {
    let p = body_pivots(body_scale(character));
    let distance = |a: usize, b: usize| {
        let d = sub(p[a], p[b]);
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    };
    [
        distance(2, 4),
        distance(7, 9),
        distance(2, 3) + distance(3, 11),
        distance(7, 8) + distance(8, 13),
    ]
    .map(|metres| (metres * 1000.).round() as u32)
}
impl Rig {
    pub fn new(c: &Character, guides: &[crate::body::DigitGuide]) -> Self {
        let scale = body_scale(c);
        let [height, leg, shoulder, hip, arm_length] = scale;
        let body_pivots = body_pivots(scale);
        let body_rotations = [
            [0., 0., 0., 1.],
            // Existing head rig, with local roll then pitch then yaw.
            head_rotation(c),
            quaternion(2, -radians(c, Joint::LeftArmRaise)),
            quaternion(0, -radians(c, Joint::LeftElbowBend)),
            quaternion(2, radians(c, Joint::RightArmRaise)),
            quaternion(0, -radians(c, Joint::RightElbowBend)),
            spine_quaternion(radians(c, Joint::SpineYaw), radians(c, Joint::SpineBend)),
            hip_rotation(
                radians(c, Joint::LeftHipFlex),
                -radians(c, Joint::LeftHipAbduction),
            ),
            quaternion(0, radians(c, Joint::LeftKneeBend)),
            hip_rotation(
                radians(c, Joint::RightHipFlex),
                radians(c, Joint::RightHipAbduction),
            ),
            quaternion(0, radians(c, Joint::RightKneeBend)),
            wrist_rotation(
                radians(c, Joint::LeftWristFlex),
                radians(c, Joint::LeftForearmTwist),
                body_pivots[3],
                body_pivots[11],
                1.,
            ),
            wrist_rotation(
                radians(c, Joint::RightWristFlex),
                radians(c, Joint::RightForearmTwist),
                body_pivots[5],
                body_pivots[12],
                -1.,
            ),
            quaternion(0, -radians(c, Joint::LeftAnkleFlex)),
            quaternion(0, -radians(c, Joint::RightAnkleFlex)),
        ];
        let mut pivots = [[0.; 3]; 37];
        let mut rotations = [[0., 0., 0., 1.]; 37];
        pivots[..15].copy_from_slice(&body_pivots);
        rotations[..15].copy_from_slice(&body_rotations);
        let mut digits = BTreeMap::new();
        let mut digit_bounds = [f32::INFINITY, f32::NEG_INFINITY];
        for (i, d) in guides.iter().enumerate() {
            let id = 15 + 2 * i;
            let wrist = PARENT[id] as u16;
            let j = match (i < 5, i.is_multiple_of(5)) {
                (true, true) => Joint::LeftThumbCurl,
                (false, true) => Joint::RightThumbCurl,
                (true, false) => Joint::LeftFingerCurl,
                (false, false) => Joint::RightFingerCurl,
            };
            let axis = unit(crate::cross(sub(d.middle, d.root), [0., 0., 1.]));
            let angle = radians(c, j);
            pivots[id] = d.root;
            pivots[id + 1] = d.middle;
            for (bone, factor) in [(id, 0.65), (id + 1, 0.55)] {
                let (s, c) = (angle * factor * 0.5).sin_cos();
                rotations[bone] = [axis[0] * s, axis[1] * s, axis[2] * s, c];
            }
            for (k, p) in d.points.iter().enumerate() {
                digit_bounds[0] = digit_bounds[0].min(p[0].abs());
                digit_bounds[1] = digit_bounds[1].max(p[1]);
                let (w, prox, dist) = match k / d.ring_len {
                    0 => (0.20, 0.80, 0.),
                    1 => (0., 0.50, 0.50),
                    2 => (0., 0.10, 0.90),
                    _ => (0., 0., 1.),
                };
                let values = [w, prox, dist, 0.];
                let ids = [wrist, id as u16, id as u16 + 1, 0];
                let joints = std::array::from_fn(|k| if values[k] == 0. { 0 } else { ids[k] });
                digits.insert(p.map(f32::to_bits), Weights { joints, values });
            }
            // Attached plates are wholly on the distal phalanx. They
            // must not alter the original digit bounds or body weights.
            for p in &d.attachments {
                digits.insert(
                    p.map(f32::to_bits),
                    Weights {
                        joints: [(id + 1) as u16, 0, 0, 0],
                        values: [1., 0., 0., 0.],
                    },
                );
            }
        }
        Self {
            pivots,
            rotations,
            height,
            leg,
            shoulder,
            hip,
            arm_length,
            digits,
            digit_bounds,
        }
    }
    pub fn with_eyes(mut self, c: &Character, centers: [[f32; 3]; 2]) -> Self {
        let gaze = spine_quaternion(radians(c, Joint::EyeYaw), -radians(c, Joint::EyePitch));
        self.pivots[35..].copy_from_slice(&centers);
        self.rotations[35..].fill(gaze);
        self
    }
    pub fn part_weights(&self, name: &str, p: [f32; 3], n: [f32; 3]) -> Weights {
        if matches!(name, "Sclera" | "Iris" | "Pupil") {
            let joint = if p[0] < 0. { 35 } else { 36 };
            Weights {
                joints: [joint, 0, 0, 0],
                values: [1., 0., 0., 0.],
            }
        } else {
            self.weights(anchor(name, p, n))
        }
    }
    fn y(&self, v: f32) -> f32 {
        y(v, self.height, self.leg)
    }
    fn arm_y(&self, v: f32) -> f32 {
        self.y(v + crate::body::arm_length_offset(v, self.arm_length)[1])
    }
    pub fn weights(&self, source: [f32; 3]) -> Weights {
        // These bounds come from the exact authored rings. All other mesh
        // vertices avoid a tree traversal without changing any weights.
        if source[0].abs() >= self.digit_bounds[0]
            && source[1] <= self.digit_bounds[1]
            && let Some(&w) = self.digits.get(&source.map(f32::to_bits))
        {
            return w;
        }
        let left = source[0] < 0.;
        let arm_joint = if left { 2 } else { 4 };
        let neck = smooth((source[1] - self.y(1.47)) / (self.y(1.54) - self.y(1.47)));
        let upper = smooth((source[1] - self.y(1.0)) / (self.y(1.14) - self.y(1.0)));
        let edge = (0.15 * self.shoulder) * upper + (0.20 * self.hip) * (1. - upper);
        let arm = (1. - neck)
            * smooth((source[0].abs() - edge) / (0.042 * self.shoulder))
            * smooth((self.y(1.50) - source[1]) / (self.y(1.50) - self.y(1.39)))
            * smooth((source[1] - 0.55 * self.height) / (0.18 * self.height));
        let elbow =
            arm * smooth((self.arm_y(1.13) - source[1]) / (self.arm_y(1.13) - self.arm_y(1.04)));
        // The leg lane fades below the pelvis, and stays laterally inside
        // the hips. It cannot capture the hanging hands beside the legs.
        let lower = smooth((self.y(0.97) - source[1]) / (self.y(0.97) - self.y(0.84)))
            * smooth((0.245 * self.hip - source[0].abs()) / (0.045 * self.hip));
        let spine = smooth((source[1] - self.y(1.0)) / (self.y(1.20) - self.y(1.0)));
        let (ids, values) = if lower > 0. {
            let hip = if left { 7 } else { 9 };
            // Spread compression over the back of the knee so the
            // fitted shell does not fold through its adjacent skin.
            let back = smooth((0.01 - source[2]) / 0.04);
            let scale = self.height * (1. + self.leg / 0.91);
            let spread = 0.045 / scale.min(1.);
            let knee = lower
                * smooth(
                    (self.y(0.60 + spread * back) - source[1])
                        / (self.y(0.60 + spread * back) - self.y(0.51 - spread * back)),
                );
            {
                let ankle =
                    knee * smooth((self.y(0.14) - source[1]) / (self.y(0.14) - self.y(0.065)));
                let ankle_id = if left { 13 } else { 14 };
                (
                    [0, hip, hip + 1, ankle_id],
                    [1. - lower, lower - knee, knee - ankle, ankle],
                )
            }
        } else if neck > 0. {
            (
                [0, 6, 1, 0],
                [(1. - neck) * (1. - spine), (1. - neck) * spine, neck, 0.],
            )
        } else if source[1]
            < if arm > 0. {
                self.arm_y(0.98)
            } else {
                self.y(0.98)
            }
        {
            let wrist = elbow
                * smooth((self.arm_y(0.98) - source[1]) / (self.arm_y(0.98) - self.arm_y(0.88)));
            let wrist_id = if left { 11 } else { 12 };
            (
                [0, arm_joint, arm_joint + 1, wrist_id],
                [1. - arm, arm - elbow, elbow - wrist, wrist],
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
        let children = PARENT
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, p)| **p == index)
            .map(|(i, _)| (i + 1).to_string())
            .collect::<Vec<_>>();
        let child = if children.is_empty() {
            String::new()
        } else {
            format!(",\"children\":[{}]", children.join(","))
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
pub(crate) fn apply_pose(
    parts: &mut [crate::Part],
    c: &Character,
    guides: &[crate::body::DigitGuide],
    centers: [[f32; 3]; 2],
) {
    if Joint::ALL.into_iter().all(|j| c.joint(j) == 0) {
        return;
    }
    let rig = Rig::new(c, guides).with_eyes(c, centers);
    for part in parts {
        for (p, n) in part.mesh.positions.iter_mut().zip(&mut part.mesh.normals) {
            let weights = rig.part_weights(part.material.name, *p, *n);
            (*p, *n) = rig.skin(*p, *n, weights);
        }
    }
}

/// Center the hand at its authored knuckle ring in posed world space.
/// This only evaluates the selected wrist and its ancestors; no mesh rebuild.
pub fn hand_view_target(character: &Character, left: bool) -> [f32; 3] {
    let rig = Rig::new(character, &[]);
    let (sign, wrist) = if left { (-1., 11) } else { (1., 12) };
    let [dx, dy] = crate::body::arm_length_offset(0.828, rig.arm_length);
    rig.skin(
        [sign * (0.356 + dx) * rig.shoulder, rig.y(0.828 + dy), 0.],
        [0., 1., 0.],
        Weights {
            joints: [wrist, 0, 0, 0],
            values: [1., 0., 0., 0.],
        },
    )
    .0
}

/// Center the selected foot between the ankle and toe pads in posed world
/// space. Uses the ankle chain, with no mesh rebuild or allocation.
pub fn foot_view_target(character: &Character, left: bool) -> [f32; 3] {
    foot_target(&Rig::new(character, &[]), left)
}

fn foot_target(rig: &Rig, left: bool) -> [f32; 3] {
    let (sign, ankle) = if left { (-1., 13) } else { (1., 14) };
    rig.skin(
        [sign * 0.102 * rig.hip, rig.y(0.045), 0.070],
        [0., 1., 0.],
        Weights {
            joints: [ankle, 0, 0, 0],
            values: [1., 0., 0., 0.],
        },
    )
    .0
}

// Frame the hips and both posed feet, reusing a single lightweight rig.
// It follows asymmetric flex/spread without rebuilding the displayed mesh.
pub fn lower_body_view_target(character: &Character) -> [f32; 3] {
    let rig = Rig::new(character, &[]);
    let left = foot_target(&rig, true);
    let right = foot_target(&rig, false);
    std::array::from_fn(|i| (rig.pivots[7][i] + rig.pivots[9][i] + left[i] + right[i]) * 0.25)
}
