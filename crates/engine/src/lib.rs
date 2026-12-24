//! Deterministic, bounded character editing without graphics, I/O, or clocks.
use std::collections::VecDeque;
use std::fmt;

const MAGIC: &[u8; 8] = b"FWRIGHT1";
const MAGIC_POSED: &[u8; 8] = b"FWRIGHT2";
const MAGIC_FULL_POSE: &[u8; 8] = b"FWRIGHT3";
const MAGIC_FINGERS: &[u8; 8] = b"FWRIGHT5";
const MAGIC_DISTAL: &[u8; 8] = b"FWRIGHT4";
const MAGIC_EXTENDED: &[u8; 8] = b"FWRIGHT6";
const MAGIC_EXPRESSION: &[u8; 8] = b"FWRIGHT7";
const MAGIC_HAIR_COLOR: &[u8; 8] = b"FWRIGHT8";
const MAGIC_LIP_FULLNESS: &[u8; 8] = b"FWRIGHT9";
const MAGIC_ARM_LENGTH: &[u8; 8] = b"FWRIGHTA";
const MAGIC_CHEST_DEPTH: &[u8; 8] = b"FWRIGHTB";
const MAGIC_GARMENT_COLOR: &[u8; 8] = b"FWRIGHTC";
const MAGIC_JAW_OPENING: &[u8; 8] = b"FWRIGHTD";
const MAGIC_EYE_GAZE: &[u8; 8] = b"FWRIGHTE";
const MAGIC_LID_CLOSURE: &[u8; 8] = b"FWRIGHTF";
const MAGIC_NECK_WIDTH: &[u8; 8] = b"FWRIGHTG";
const MAGIC_ARM_GIRTH: &[u8; 8] = b"FWRIGHTH";
const MAGIC_FOREARM_TWIST: &[u8; 8] = b"FWRIGHTI";
const MAGIC_HIP_ABDUCTION: &[u8; 8] = b"FWRIGHTJ";
const MAGIC_THIGH_GIRTH: &[u8; 8] = b"FWRIGHTK";
const MAGIC_COILED_CROP: &[u8; 8] = b"FWRIGHTL";
const MAGIC_LONGER_BOB: &[u8; 8] = b"FWRIGHTM";
const MAGIC_HEAD_PITCH: &[u8; 8] = b"FWRIGHTN";
const MAGIC_HEAD_ROLL: &[u8; 8] = b"FWRIGHTO";
const LEGACY_JOINTS: usize = 19;
const V14_JOINTS: usize = 21;
const V18_JOINTS: usize = 23;
const V19_JOINTS: usize = 25;
const V23_JOINTS: usize = 26;
const LEGACY_APPEARANCES: usize = 4;
const V8_APPEARANCES: usize = 5;
const V6_MORPHS: usize = 16;
const V7_MORPHS: usize = 17;
const V9_MORPHS: usize = 18;
const V10_MORPHS: usize = 19;
const V11_MORPHS: usize = 20;
const V13_MORPHS: usize = 21;
const V15_MORPHS: usize = 22;
const V16_MORPHS: usize = 23;
const V17_MORPHS: usize = 24;
const LEGACY_MORPHS: usize = 12;
pub const HISTORY_LIMIT: usize = 128;
pub const PROJECT_V1_BYTES: usize = 8 + 12 * 2 + 4 + 8;
/// Maximum accepted canonical project size; neutral projects retain v1.
pub const PROJECT_V2_BYTES: usize = PROJECT_V1_BYTES + 10;
pub const PROJECT_V3_BYTES: usize = PROJECT_V1_BYTES + 20;
pub const PROJECT_V4_BYTES: usize = PROJECT_V1_BYTES + 30;
pub const PROJECT_V5_BYTES: usize = PROJECT_V1_BYTES + 2 * LEGACY_JOINTS;
pub const PROJECT_V6_BYTES: usize = PROJECT_V5_BYTES + 2 * (V6_MORPHS - LEGACY_MORPHS);
pub const PROJECT_V7_BYTES: usize = PROJECT_V5_BYTES + 2 * (V7_MORPHS - LEGACY_MORPHS);
pub const PROJECT_V8_BYTES: usize = PROJECT_V7_BYTES + 1;
pub const PROJECT_V9_BYTES: usize = PROJECT_V8_BYTES + 2;
pub const PROJECT_V10_BYTES: usize = PROJECT_V9_BYTES + 2;
pub const PROJECT_V11_BYTES: usize = PROJECT_V10_BYTES + 2;
pub const PROJECT_V12_BYTES: usize = PROJECT_V11_BYTES + 2;
pub const PROJECT_V13_BYTES: usize = PROJECT_V12_BYTES + 2;
pub const PROJECT_V14_BYTES: usize = PROJECT_V13_BYTES + 4;
pub const PROJECT_V15_BYTES: usize = PROJECT_V14_BYTES + 2;
pub const PROJECT_V16_BYTES: usize = PROJECT_V15_BYTES + 2;
pub const PROJECT_V17_BYTES: usize = PROJECT_V16_BYTES + 2;
pub const PROJECT_V18_BYTES: usize = PROJECT_V17_BYTES + 4;
pub const PROJECT_V19_BYTES: usize = PROJECT_V18_BYTES + 4;
pub const PROJECT_V22_BYTES: usize = PROJECT_V19_BYTES + 2;
pub const PROJECT_V23_BYTES: usize = PROJECT_V22_BYTES + 2;
pub const PROJECT_BYTES: usize = PROJECT_V23_BYTES + 2;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Morph {
    Height,
    ShoulderWidth,
    WaistWidth,
    HipWidth,
    HeadWidth,
    JawWidth,
    NoseWidth,
    EyeSpacing,
    BrowHeight,
    ChinDepth,
    BodyMass,
    LegLength,
    NoseProjection,
    MouthWidth,
    EarProjection,
    EyeOpening,
    Smile,
    LipFullness,
    ArmLength,
    ChestDepth,
    JawOpening,
    LidClosure,
    NeckWidth,
    UpperArmGirth,
    ThighGirth,
}
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeRegion {
    Body,
    Face,
}
impl Morph {
    /// Explicitly classify every control so adding a morph requires a region.
    pub const fn region(self) -> ShapeRegion {
        match self {
            Self::Height
            | Self::ShoulderWidth
            | Self::WaistWidth
            | Self::HipWidth
            | Self::BodyMass
            | Self::LegLength
            | Self::ArmLength
            | Self::ChestDepth
            | Self::NeckWidth
            | Self::UpperArmGirth
            | Self::ThighGirth => ShapeRegion::Body,
            Self::HeadWidth
            | Self::JawWidth
            | Self::NoseWidth
            | Self::EyeSpacing
            | Self::BrowHeight
            | Self::ChinDepth
            | Self::NoseProjection
            | Self::MouthWidth
            | Self::EarProjection
            | Self::EyeOpening
            | Self::Smile
            | Self::LipFullness
            | Self::JawOpening
            | Self::LidClosure => ShapeRegion::Face,
        }
    }
    pub const ALL: [Self; 25] = [
        Self::Height,
        Self::ShoulderWidth,
        Self::WaistWidth,
        Self::HipWidth,
        Self::HeadWidth,
        Self::JawWidth,
        Self::NoseWidth,
        Self::EyeSpacing,
        Self::BrowHeight,
        Self::ChinDepth,
        Self::BodyMass,
        Self::LegLength,
        Self::NoseProjection,
        Self::MouthWidth,
        Self::EarProjection,
        Self::EyeOpening,
        Self::Smile,
        Self::LipFullness,
        Self::ArmLength,
        Self::ChestDepth,
        Self::JawOpening,
        Self::LidClosure,
        Self::NeckWidth,
        Self::UpperArmGirth,
        Self::ThighGirth,
    ];
}
/// Original starting shapes; appearance and pose are deliberately independent.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProportionPreset {
    Balanced,
    Longline,
    Broad,
    Compact,
}
impl ProportionPreset {
    pub const ALL: [Self; 4] = [Self::Balanced, Self::Longline, Self::Broad, Self::Compact];
    fn morphs(self) -> [i16; Morph::ALL.len()] {
        match self {
            Self::Balanced => [0; Morph::ALL.len()],
            Self::Longline => [
                400, -200, -300, -200, -100, 100, -200, -100, 100, -100, -300, 400, 200, -200,
                -200, 100, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
            Self::Broad => [
                100, 500, 300, 400, 100, -100, 300, 100, -100, 200, 400, -100, -100, 200, 200,
                -100, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
            Self::Compact => [
                -400, 0, 100, 100, 200, 200, -200, 100, 200, -100, 100, -400, 0, -100, 100, 200, 0,
                0, 0, 0, 0, 0, 0, 0, 0,
            ],
        }
    }
}
/// Editable structural face starting points, independent of body and expression.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacePreset {
    Neutral,
    Soft,
    Angular,
    Narrow,
}
impl FacePreset {
    pub const ALL: [Self; 4] = [Self::Neutral, Self::Soft, Self::Angular, Self::Narrow];
    const FIELDS: [Morph; 11] = [
        Morph::HeadWidth,
        Morph::JawWidth,
        Morph::NoseWidth,
        Morph::EyeSpacing,
        Morph::BrowHeight,
        Morph::ChinDepth,
        Morph::NoseProjection,
        Morph::MouthWidth,
        Morph::EarProjection,
        Morph::EyeOpening,
        Morph::LipFullness,
    ];
    fn values(self) -> [i16; Self::FIELDS.len()] {
        match self {
            Self::Neutral => [0; Self::FIELDS.len()],
            Self::Soft => [350, -350, -150, 250, 100, -300, -250, 250, 0, 150, 450],
            Self::Angular => [100, 600, 250, -200, -150, 500, 400, 150, -100, -100, -250],
            Self::Narrow => [-400, -450, -450, -200, 350, 200, 500, -250, 300, 200, -100],
        }
    }
}
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Skin,
    Eyes,
    Hair,
    Outfit,
    HairColor,
    TopColor,
    BottomColor,
}
impl Appearance {
    pub const ALL: [Self; 7] = [
        Self::Skin,
        Self::Eyes,
        Self::Hair,
        Self::Outfit,
        Self::HairColor,
        Self::TopColor,
        Self::BottomColor,
    ];
    pub const fn count(self) -> u8 {
        match self {
            Self::Skin => 8,
            Self::Eyes => 6,
            Self::Hair => 6,
            Self::Outfit => 3,
            Self::HairColor => 6,
            Self::TopColor | Self::BottomColor => 7,
        }
    }
}
/// Original bounded pose axes, measured in tenths of one degree.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joint {
    HeadYaw,
    LeftArmRaise,
    RightArmRaise,
    LeftElbowBend,
    RightElbowBend,
    SpineYaw,
    LeftHipFlex,
    RightHipFlex,
    LeftKneeBend,
    RightKneeBend,
    LeftWristFlex,
    RightWristFlex,
    LeftAnkleFlex,
    RightAnkleFlex,
    SpineBend,
    LeftFingerCurl,
    RightFingerCurl,
    LeftThumbCurl,
    RightThumbCurl,
    EyeYaw,
    EyePitch,
    LeftForearmTwist,
    RightForearmTwist,
    LeftHipAbduction,
    RightHipAbduction,
    HeadPitch,
    HeadRoll,
}
/// Session-only inspection groups, with stable adapter identifiers.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoseRegion {
    Core,
    Arms,
    Legs,
}
impl Joint {
    /// Exhaustive classification keeps new pose controls visible in a region.
    pub const fn region(self) -> PoseRegion {
        match self {
            Self::HeadYaw
            | Self::SpineYaw
            | Self::SpineBend
            | Self::EyeYaw
            | Self::EyePitch
            | Self::HeadPitch
            | Self::HeadRoll => PoseRegion::Core,
            Self::LeftArmRaise
            | Self::RightArmRaise
            | Self::LeftElbowBend
            | Self::RightElbowBend
            | Self::LeftWristFlex
            | Self::RightWristFlex
            | Self::LeftFingerCurl
            | Self::RightFingerCurl
            | Self::LeftThumbCurl
            | Self::RightThumbCurl
            | Self::LeftForearmTwist
            | Self::RightForearmTwist => PoseRegion::Arms,
            Self::LeftHipFlex
            | Self::RightHipFlex
            | Self::LeftKneeBend
            | Self::RightKneeBend
            | Self::LeftAnkleFlex
            | Self::RightAnkleFlex
            | Self::LeftHipAbduction
            | Self::RightHipAbduction => PoseRegion::Legs,
        }
    }
    pub const ALL: [Self; 27] = [
        Self::HeadYaw,
        Self::LeftArmRaise,
        Self::RightArmRaise,
        Self::LeftElbowBend,
        Self::RightElbowBend,
        Self::SpineYaw,
        Self::LeftHipFlex,
        Self::RightHipFlex,
        Self::LeftKneeBend,
        Self::RightKneeBend,
        Self::LeftWristFlex,
        Self::RightWristFlex,
        Self::LeftAnkleFlex,
        Self::RightAnkleFlex,
        Self::SpineBend,
        Self::LeftFingerCurl,
        Self::RightFingerCurl,
        Self::LeftThumbCurl,
        Self::RightThumbCurl,
        Self::EyeYaw,
        Self::EyePitch,
        Self::LeftForearmTwist,
        Self::RightForearmTwist,
        Self::LeftHipAbduction,
        Self::RightHipAbduction,
        Self::HeadPitch,
        Self::HeadRoll,
    ];
    pub const fn range(self) -> (i16, i16) {
        match self {
            Self::HeadYaw => (-450, 450),
            Self::HeadPitch => (-300, 300),
            Self::HeadRoll => (-250, 250),
            Self::EyeYaw => (-300, 300),
            Self::EyePitch => (-200, 200),
            Self::LeftForearmTwist | Self::RightForearmTwist => (-700, 700),
            Self::LeftHipAbduction | Self::RightHipAbduction => (-150, 450),
            Self::LeftArmRaise | Self::RightArmRaise => (0, 750),
            Self::LeftElbowBend
            | Self::RightElbowBend
            | Self::LeftKneeBend
            | Self::RightKneeBend => (0, 950),
            Self::SpineYaw => (-300, 300),
            Self::LeftWristFlex | Self::RightWristFlex => (-450, 450),
            Self::LeftAnkleFlex | Self::RightAnkleFlex => (-250, 300),
            Self::SpineBend => (-250, 350),
            Self::LeftFingerCurl | Self::RightFingerCurl => (0, 900),
            Self::LeftThumbCurl | Self::RightThumbCurl => (0, 650),
            Self::LeftHipFlex | Self::RightHipFlex => (-200, 600),
        }
    }
}
/// Editable facial expressions, independent of structural shape and pose.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpressionPreset {
    Neutral,
    GentleSmile,
    OpenMouth,
    Blink,
}
impl ExpressionPreset {
    pub const ALL: [Self; 4] = [
        Self::Neutral,
        Self::GentleSmile,
        Self::OpenMouth,
        Self::Blink,
    ];
    const FIELDS: [Morph; 3] = [Morph::Smile, Morph::JawOpening, Morph::LidClosure];
    /// Current preset advances to the next; a custom expression returns to neutral.
    pub fn next_for(character: &Character) -> Self {
        let current = Self::FIELDS.map(|field| character.morph(field));
        Self::ALL
            .into_iter()
            .position(|preset| preset.values() == current)
            .map_or(Self::Neutral, |i| Self::ALL[(i + 1) % Self::ALL.len()])
    }
    fn values(self) -> [i16; 3] {
        match self {
            Self::Neutral => [0, 0, 0],
            Self::GentleSmile => [450, 0, 0],
            Self::OpenMouth => [100, 350, 0],
            Self::Blink => [0, 0, 1000],
        }
    }
}
/// Original editable pose starting points; no change to the project format.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosePreset {
    Neutral,
    Relaxed,
    OpenArms,
    Step,
}
impl PosePreset {
    pub const ALL: [Self; 4] = [Self::Neutral, Self::Relaxed, Self::OpenArms, Self::Step];

    fn joints(self) -> [i16; Joint::ALL.len()] {
        use Joint::*;
        let fields: &[(Joint, i16)] = match self {
            Self::Neutral => &[],
            Self::Relaxed => &[
                (LeftArmRaise, 120),
                (RightArmRaise, 120),
                (LeftElbowBend, 100),
                (RightElbowBend, 100),
                (LeftFingerCurl, 200),
                (RightFingerCurl, 200),
                (LeftThumbCurl, 100),
                (RightThumbCurl, 100),
            ],
            Self::OpenArms => &[
                (LeftArmRaise, 220),
                (RightArmRaise, 220),
                (LeftElbowBend, 100),
                (RightElbowBend, 100),
                (LeftHipAbduction, 100),
                (RightHipAbduction, 100),
            ],
            Self::Step => &[
                (HeadYaw, 80),
                (SpineYaw, -80),
                (LeftArmRaise, 180),
                (RightArmRaise, 100),
                (LeftElbowBend, 200),
                (RightElbowBend, 100),
                (LeftHipFlex, 180),
                (RightHipFlex, -80),
                (LeftKneeBend, 260),
                (RightKneeBend, 80),
                (LeftAnkleFlex, -50),
                (RightAnkleFlex, 50),
                (LeftFingerCurl, 200),
                (RightFingerCurl, 200),
                (LeftThumbCurl, 100),
                (RightThumbCurl, 100),
            ],
        };
        let mut pose = [0; Joint::ALL.len()];
        for &(joint, value) in fields {
            pose[joint as usize] = value;
        }
        pose
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    SetMorph(Morph, i16),
    SetAppearance(Appearance, u8),
    SetJoint(Joint, i16),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfRange,
    InvalidFile,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange => f.write_str("value outside the supported range"),
            Self::InvalidFile => f.write_str("invalid or unsupported project"),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Character {
    morphs: [i16; Morph::ALL.len()],
    appearance: [u8; Appearance::ALL.len()],
    joints: [i16; Joint::ALL.len()],
}
impl Character {
    pub fn morph(&self, morph: Morph) -> i16 {
        self.morphs[morph as usize]
    }
    pub fn appearance(&self, kind: Appearance) -> u8 {
        self.appearance[kind as usize]
    }
    pub fn joint(&self, joint: Joint) -> i16 {
        self.joints[joint as usize]
    }
    fn edit(&mut self, command: Command) -> Result<bool, Error> {
        match command {
            Command::SetMorph(morph, value) => {
                if !(-1000..=1000).contains(&value) {
                    return Err(Error::OutOfRange);
                }
                let field = &mut self.morphs[morph as usize];
                Ok(std::mem::replace(field, value) != value)
            }
            Command::SetJoint(joint, value) => {
                let (lo, hi) = joint.range();
                if !(lo..=hi).contains(&value) {
                    return Err(Error::OutOfRange);
                }
                Ok(std::mem::replace(&mut self.joints[joint as usize], value) != value)
            }
            Command::SetAppearance(kind, value) => {
                if value >= kind.count() {
                    return Err(Error::OutOfRange);
                }
                let field = &mut self.appearance[kind as usize];
                Ok(std::mem::replace(field, value) != value)
            }
        }
    }
    fn pose_count(&self) -> usize {
        if self.joint(Joint::HeadRoll) != 0 {
            Joint::ALL.len()
        } else if self.joint(Joint::HeadPitch) != 0 {
            V23_JOINTS
        } else if self.joints[V18_JOINTS..V19_JOINTS].iter().any(|&v| v != 0) {
            V19_JOINTS
        } else if self.joints[V14_JOINTS..V18_JOINTS].iter().any(|&v| v != 0) {
            V18_JOINTS
        } else if self.joints[LEGACY_JOINTS..V14_JOINTS]
            .iter()
            .any(|&v| v != 0)
        {
            V14_JOINTS
        } else if self.joints[15..LEGACY_JOINTS].iter().any(|&v| v != 0) {
            LEGACY_JOINTS
        } else if self.joints[10..15].iter().any(|&v| v != 0) {
            15
        } else if self.joints[5..10].iter().any(|&v| v != 0) {
            10
        } else if self.joints[..5].iter().any(|&v| v != 0) {
            5
        } else {
            0
        }
    }
    fn appearance_count(&self) -> usize {
        if self.pose_count() > LEGACY_JOINTS
            || self.morph(Morph::JawOpening) != 0
            || self.morph(Morph::LidClosure) != 0
            || self.morph(Morph::NeckWidth) != 0
            || self.morph(Morph::UpperArmGirth) != 0
            || self.morph(Morph::ThighGirth) != 0
            || self.appearance(Appearance::TopColor) != 0
            || self.appearance(Appearance::BottomColor) != 0
        {
            Appearance::ALL.len()
        } else if self.appearance(Appearance::HairColor) != 0
            || self.morph(Morph::LipFullness) != 0
            || self.morph(Morph::ArmLength) != 0
            || self.morph(Morph::ChestDepth) != 0
        {
            V8_APPEARANCES
        } else {
            LEGACY_APPEARANCES
        }
    }
    fn morph_count(&self) -> usize {
        if self.morph(Morph::ThighGirth) != 0 {
            Morph::ALL.len()
        } else if self.pose_count() > V14_JOINTS || self.morph(Morph::UpperArmGirth) != 0 {
            V17_MORPHS
        } else if self.morph(Morph::NeckWidth) != 0 {
            V16_MORPHS
        } else if self.morph(Morph::LidClosure) != 0 {
            V15_MORPHS
        } else if self.pose_count() > LEGACY_JOINTS || self.morph(Morph::JawOpening) != 0 {
            V13_MORPHS
        } else if self.morph(Morph::ChestDepth) != 0 || self.appearance_count() > V8_APPEARANCES {
            V11_MORPHS
        } else if self.morph(Morph::ArmLength) != 0 {
            V10_MORPHS
        } else if self.morph(Morph::LipFullness) != 0 {
            V9_MORPHS
        } else if self.appearance_count() > LEGACY_APPEARANCES || self.morph(Morph::Smile) != 0 {
            V7_MORPHS
        } else if self.morphs[LEGACY_MORPHS..V6_MORPHS]
            .iter()
            .any(|&v| v != 0)
        {
            V6_MORPHS
        } else {
            LEGACY_MORPHS
        }
    }
    fn payload(&self) -> impl Iterator<Item = u8> + '_ {
        // Later hair values use distinct magic and the same bounded full-width layout.
        let hair = self.appearance(Appearance::Hair);
        let extended_hair = hair >= 4;
        let head_pitch = self.joint(Joint::HeadPitch) != 0;
        let head_roll = self.joint(Joint::HeadRoll) != 0;
        let morph_count = if extended_hair || head_pitch || head_roll {
            Morph::ALL.len()
        } else {
            self.morph_count()
        };
        let pose_count = self.pose_count();
        let count = if head_roll {
            Joint::ALL.len()
        } else if head_pitch {
            V23_JOINTS
        } else if morph_count > V17_MORPHS {
            V19_JOINTS
        } else if pose_count > V14_JOINTS {
            pose_count
        } else if morph_count > V13_MORPHS || self.pose_count() > LEGACY_JOINTS {
            V14_JOINTS
        } else if morph_count > LEGACY_MORPHS {
            LEGACY_JOINTS
        } else {
            self.pose_count()
        };
        let appearance_count = if extended_hair {
            Appearance::ALL.len()
        } else {
            self.appearance_count()
        };
        let magic = if head_roll {
            MAGIC_HEAD_ROLL
        } else if head_pitch {
            MAGIC_HEAD_PITCH
        } else if hair == 5 {
            MAGIC_LONGER_BOB
        } else if hair == 4 {
            MAGIC_COILED_CROP
        } else if morph_count > V17_MORPHS {
            MAGIC_THIGH_GIRTH
        } else if count > V18_JOINTS {
            MAGIC_HIP_ABDUCTION
        } else if count > V14_JOINTS {
            MAGIC_FOREARM_TWIST
        } else if morph_count > V16_MORPHS {
            MAGIC_ARM_GIRTH
        } else if morph_count > V15_MORPHS {
            MAGIC_NECK_WIDTH
        } else if morph_count > V13_MORPHS {
            MAGIC_LID_CLOSURE
        } else if count > LEGACY_JOINTS {
            MAGIC_EYE_GAZE
        } else if morph_count > V11_MORPHS {
            MAGIC_JAW_OPENING
        } else if appearance_count > V8_APPEARANCES {
            MAGIC_GARMENT_COLOR
        } else if morph_count > V10_MORPHS {
            MAGIC_CHEST_DEPTH
        } else if morph_count > V9_MORPHS {
            MAGIC_ARM_LENGTH
        } else if morph_count > V7_MORPHS {
            MAGIC_LIP_FULLNESS
        } else if appearance_count > LEGACY_APPEARANCES {
            MAGIC_HAIR_COLOR
        } else {
            match morph_count {
                V6_MORPHS => MAGIC_EXTENDED,
                LEGACY_MORPHS => match count {
                    19 => MAGIC_FINGERS,
                    15 => MAGIC_DISTAL,
                    10 => MAGIC_FULL_POSE,
                    5 => MAGIC_POSED,
                    _ => MAGIC,
                },
                _ => MAGIC_EXPRESSION,
            }
        };
        magic
            .iter()
            .copied()
            .chain(
                self.morphs[..morph_count]
                    .iter()
                    .flat_map(|v| v.to_le_bytes()),
            )
            .chain(self.appearance[..appearance_count].iter().copied())
            .chain(self.joints[..count].iter().flat_map(|v| v.to_le_bytes()))
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(PROJECT_BYTES);
        bytes.extend(self.payload());
        bytes.extend_from_slice(&fingerprint_bytes(&bytes).to_le_bytes());
        bytes
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let (posed, morph_count, appearance_count) = match bytes.len() {
            PROJECT_V1_BYTES if &bytes[..8] == MAGIC => (0, LEGACY_MORPHS, LEGACY_APPEARANCES),
            PROJECT_V2_BYTES if &bytes[..8] == MAGIC_POSED => {
                (5, LEGACY_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V3_BYTES if &bytes[..8] == MAGIC_FULL_POSE => {
                (10, LEGACY_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V4_BYTES if &bytes[..8] == MAGIC_DISTAL => {
                (15, LEGACY_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V5_BYTES if &bytes[..8] == MAGIC_FINGERS => {
                (19, LEGACY_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V6_BYTES if &bytes[..8] == MAGIC_EXTENDED => {
                (LEGACY_JOINTS, V6_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V7_BYTES if &bytes[..8] == MAGIC_EXPRESSION => {
                (LEGACY_JOINTS, V7_MORPHS, LEGACY_APPEARANCES)
            }
            PROJECT_V8_BYTES if &bytes[..8] == MAGIC_HAIR_COLOR => {
                (LEGACY_JOINTS, V7_MORPHS, V8_APPEARANCES)
            }
            PROJECT_V9_BYTES if &bytes[..8] == MAGIC_LIP_FULLNESS => {
                (LEGACY_JOINTS, V9_MORPHS, V8_APPEARANCES)
            }
            PROJECT_V10_BYTES if &bytes[..8] == MAGIC_ARM_LENGTH => {
                (LEGACY_JOINTS, V10_MORPHS, V8_APPEARANCES)
            }
            PROJECT_V11_BYTES if &bytes[..8] == MAGIC_CHEST_DEPTH => {
                (LEGACY_JOINTS, V11_MORPHS, V8_APPEARANCES)
            }
            PROJECT_V12_BYTES if &bytes[..8] == MAGIC_GARMENT_COLOR => {
                (LEGACY_JOINTS, V11_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V13_BYTES if &bytes[..8] == MAGIC_JAW_OPENING => {
                (LEGACY_JOINTS, V13_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V14_BYTES if &bytes[..8] == MAGIC_EYE_GAZE => {
                (V14_JOINTS, V13_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V15_BYTES if &bytes[..8] == MAGIC_LID_CLOSURE => {
                (V14_JOINTS, V15_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V16_BYTES if &bytes[..8] == MAGIC_NECK_WIDTH => {
                (V14_JOINTS, V16_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V17_BYTES if &bytes[..8] == MAGIC_ARM_GIRTH => {
                (V14_JOINTS, V17_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V18_BYTES if &bytes[..8] == MAGIC_FOREARM_TWIST => {
                (V18_JOINTS, V17_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V19_BYTES if &bytes[..8] == MAGIC_HIP_ABDUCTION => {
                (V19_JOINTS, V17_MORPHS, Appearance::ALL.len())
            }
            PROJECT_V22_BYTES
                if [
                    &MAGIC_THIGH_GIRTH[..],
                    &MAGIC_COILED_CROP[..],
                    &MAGIC_LONGER_BOB[..],
                ]
                .contains(&&bytes[..8]) =>
            {
                (V19_JOINTS, Morph::ALL.len(), Appearance::ALL.len())
            }
            PROJECT_V23_BYTES if &bytes[..8] == MAGIC_HEAD_PITCH => {
                (V23_JOINTS, Morph::ALL.len(), Appearance::ALL.len())
            }
            PROJECT_BYTES if &bytes[..8] == MAGIC_HEAD_ROLL => {
                (Joint::ALL.len(), Morph::ALL.len(), Appearance::ALL.len())
            }
            _ => return Err(Error::InvalidFile),
        };
        let payload_end = bytes.len() - 8;
        if bytes[payload_end..] != fingerprint_bytes(&bytes[..payload_end]).to_le_bytes() {
            return Err(Error::InvalidFile);
        }
        let mut character = Self::default();
        let morph_end = 8 + 2 * morph_count;
        let appearance_end = morph_end + appearance_count;
        for (morph, pair) in Morph::ALL
            .iter()
            .zip(bytes[8..morph_end].as_chunks::<2>().0)
        {
            character
                .edit(Command::SetMorph(
                    *morph,
                    i16::from_le_bytes([pair[0], pair[1]]),
                ))
                .map_err(|_| Error::InvalidFile)?;
        }
        for (kind, value) in Appearance::ALL
            .iter()
            .zip(&bytes[morph_end..appearance_end])
        {
            character
                .edit(Command::SetAppearance(*kind, *value))
                .map_err(|_| Error::InvalidFile)?;
        }
        if posed > 0 {
            for (joint, pair) in Joint::ALL
                .iter()
                .zip(bytes[appearance_end..payload_end].as_chunks::<2>().0)
            {
                character
                    .edit(Command::SetJoint(
                        *joint,
                        i16::from_le_bytes([pair[0], pair[1]]),
                    ))
                    .map_err(|_| Error::InvalidFile)?;
            }
        }
        // V24 adds only roll and is canonical only when roll is nonzero.
        if &bytes[..8] == MAGIC_HEAD_ROLL {
            return if character.joint(Joint::HeadRoll) != 0 {
                Ok(character)
            } else {
                Err(Error::InvalidFile)
            };
        }
        // V23 requires nonzero pitch; resetting it retains the exact older spelling,
        // including the two legacy hair-only full-width formats.
        if &bytes[..8] == MAGIC_HEAD_PITCH {
            return if character.joint(Joint::HeadPitch) != 0 {
                Ok(character)
            } else {
                Err(Error::InvalidFile)
            };
        }
        // Each appended hair style requires its own exact magic.
        let coiled_crop = &bytes[..8] == MAGIC_COILED_CROP;
        let longer_bob = &bytes[..8] == MAGIC_LONGER_BOB;
        let hair = character.appearance(Appearance::Hair);
        if coiled_crop != (hair == 4) || longer_bob != (hair == 5) {
            return Err(Error::InvalidFile);
        }
        if coiled_crop || longer_bob {
            return Ok(character);
        }
        // Every appended morph version requires a nonzero field in that
        // version; older project encodings keep their minimal pose spelling.
        if character.appearance_count() != appearance_count
            || character.morph_count() != morph_count
        {
            return Err(Error::InvalidFile);
        }
        if (morph_count == LEGACY_MORPHS
            || (posed > LEGACY_JOINTS && morph_count <= V13_MORPHS)
            || (posed > V14_JOINTS && morph_count <= V17_MORPHS))
            && character.pose_count() != posed
        {
            return Err(Error::InvalidFile);
        }
        Ok(character)
    }
    /// FNV-1a over canonical payload (diagnostic only, not a security hash).
    pub fn fingerprint(&self) -> u64 {
        self.payload().fold(FNV_OFFSET, fnv_step)
    }
}
const FNV_OFFSET: u64 = 0xcbf29ce484222325;
fn fnv_step(hash: u64, byte: u8) -> u64 {
    (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
}
fn fingerprint_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().copied().fold(FNV_OFFSET, fnv_step)
}

#[derive(Debug, Default)]
pub struct Editor {
    character: Character,
    reference: Character,
    comparing: bool,
    undo: VecDeque<Character>,
    redo: Vec<Character>,
}
impl Editor {
    pub fn new(character: Character) -> Self {
        Self {
            reference: character.clone(),
            character,
            ..Self::default()
        }
    }
    pub fn character(&self) -> &Character {
        &self.character
    }
    /// Session-only reference preview. Persistence always reads character().
    pub fn display_character(&self) -> &Character {
        if self.comparing {
            &self.reference
        } else {
            &self.character
        }
    }
    pub fn is_comparing(&self) -> bool {
        self.comparing
    }
    pub fn mark_reference(&mut self) -> bool {
        let changed = self.reference != self.character;
        self.reference = self.character.clone();
        self.comparing = false;
        changed
    }
    pub fn toggle_comparison(&mut self) -> bool {
        if self.reference == self.character {
            return false;
        }
        self.comparing = !self.comparing;
        true
    }
    pub fn apply(&mut self, command: Command) -> Result<bool, Error> {
        let previous = self.character.clone();
        if !self.character.edit(command)? {
            return Ok(false);
        }
        self.remember(previous);
        self.redo.clear();
        self.comparing = false;
        Ok(true)
    }
    /// Replace only shape parameters as one undoable edit. No-op preserves redo.
    pub fn apply_preset(&mut self, preset: ProportionPreset) -> bool {
        self.replace_morphs(preset.morphs())
    }
    /// Apply the body subset of a starting shape without changing facial
    /// identity, expression, appearance, or the authored joint pose.
    pub fn apply_body_preset(&mut self, preset: ProportionPreset) -> bool {
        let mut morphs = self.character.morphs;
        let values = preset.morphs();
        for field in Morph::ALL {
            if field.region() == ShapeRegion::Body {
                morphs[field as usize] = values[field as usize];
            }
        }
        self.replace_morphs(morphs)
    }
    /// Replace structural face parameters only; preserve expression and body.
    pub fn apply_face_preset(&mut self, preset: FacePreset) -> bool {
        let mut morphs = self.character.morphs;
        for (field, value) in FacePreset::FIELDS.into_iter().zip(preset.values()) {
            morphs[field as usize] = value;
        }
        self.replace_morphs(morphs)
    }
    /// Replace just the three expression fields as one undoable edit.
    pub fn apply_expression_preset(&mut self, preset: ExpressionPreset) -> bool {
        let mut morphs = self.character.morphs;
        for (field, value) in ExpressionPreset::FIELDS.into_iter().zip(preset.values()) {
            morphs[field as usize] = value;
        }
        self.replace_morphs(morphs)
    }
    /// Transfer the three expression morphs without changing identity, pose or appearance.
    pub fn copy_expression(&mut self, source: &Character) -> bool {
        let mut morphs = self.character.morphs;
        for field in ExpressionPreset::FIELDS {
            morphs[field as usize] = source.morph(field);
        }
        self.replace_morphs(morphs)
    }
    /// Transfer a validated character's body or structural face shape only.
    /// Facial expressions are deliberately excluded from the Face region.
    pub fn copy_shape(&mut self, source: &Character, region: ShapeRegion) -> bool {
        let mut morphs = self.character.morphs;
        match region {
            ShapeRegion::Body => {
                for field in Morph::ALL {
                    if field.region() == ShapeRegion::Body {
                        morphs[field as usize] = source.morph(field);
                    }
                }
            }
            ShapeRegion::Face => {
                for field in FacePreset::FIELDS {
                    morphs[field as usize] = source.morph(field);
                }
            }
        }
        self.replace_morphs(morphs)
    }
    fn replace_morphs(&mut self, morphs: [i16; Morph::ALL.len()]) -> bool {
        if self.character.morphs == morphs {
            return false;
        }
        let previous = self.character.clone();
        self.character.morphs = morphs;
        self.remember(previous);
        self.redo.clear();
        self.comparing = false;
        true
    }
    /// Reflect the pose across the sagittal plane. Shape and appearance
    /// are unchanged; yaw directions reverse and left/right anatomical
    /// controls trade values because their joint axes already mirror.
    pub fn mirror_pose(&mut self) -> bool {
        let mut pose = self.character.joints;
        for (left, right) in [
            (Joint::LeftArmRaise, Joint::RightArmRaise),
            (Joint::LeftElbowBend, Joint::RightElbowBend),
            (Joint::LeftHipFlex, Joint::RightHipFlex),
            (Joint::LeftKneeBend, Joint::RightKneeBend),
            (Joint::LeftWristFlex, Joint::RightWristFlex),
            (Joint::LeftAnkleFlex, Joint::RightAnkleFlex),
            (Joint::LeftFingerCurl, Joint::RightFingerCurl),
            (Joint::LeftThumbCurl, Joint::RightThumbCurl),
            (Joint::LeftForearmTwist, Joint::RightForearmTwist),
            (Joint::LeftHipAbduction, Joint::RightHipAbduction),
        ] {
            pose.swap(left as usize, right as usize);
        }
        pose[Joint::HeadYaw as usize] = -pose[Joint::HeadYaw as usize];
        pose[Joint::HeadRoll as usize] = -pose[Joint::HeadRoll as usize];
        pose[Joint::EyeYaw as usize] = -pose[Joint::EyeYaw as usize];
        pose[Joint::SpineYaw as usize] = -pose[Joint::SpineYaw as usize];
        self.replace_pose(pose)
    }
    /// Replace only the joint pose as one undoable edit.
    pub fn apply_pose_preset(&mut self, preset: PosePreset) -> bool {
        self.replace_pose(preset.joints())
    }
    /// Transfer all joint values from another validated character as a single
    /// edit, without replacing the working character's shape or appearance.
    pub fn copy_pose(&mut self, source: &Character) -> bool {
        self.replace_pose(source.joints)
    }
    /// Neutralize the complete pose as one undoable edit.
    pub fn reset_pose(&mut self) -> bool {
        self.replace_pose([0; Joint::ALL.len()])
    }
    fn replace_pose(&mut self, pose: [i16; Joint::ALL.len()]) -> bool {
        if self.character.joints == pose {
            return false;
        }
        let previous = self.character.clone();
        self.character.joints = pose;
        self.remember(previous);
        self.redo.clear();
        self.comparing = false;
        true
    }
    fn remember(&mut self, character: Character) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(character);
    }
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop_back() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.character, previous));
        self.comparing = false;
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        let previous = std::mem::replace(&mut self.character, next);
        self.remember(previous);
        self.comparing = false;
        true
    }
}
