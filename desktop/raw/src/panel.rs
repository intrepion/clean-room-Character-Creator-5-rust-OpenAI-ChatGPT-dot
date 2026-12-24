//! Original dependency-free editor panel. The same logical rectangles drive
//! hit testing and GPU geometry; resizing changes the coordinate transform.
use crate::{Session, ViewAngle};
use formwright_engine::{
    Appearance, ExpressionPreset, FacePreset, Joint, Morph, PosePreset, ProportionPreset,
    ShapeRegion,
};

const W: f32 = 224.;
const H: f32 = 760.;
const TEXT: [f32; 3] = [0.78, 0.86, 0.91];
const ACCENT: [f32; 3] = [0.18, 0.62, 0.58];
const TILE: [f32; 3] = [0.045, 0.065, 0.09];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeGroup {
    #[default]
    All,
    Body,
    Face,
}
impl ShapeGroup {
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Body,
            Self::Body => Self::Face,
            Self::Face => Self::All,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "ALL/G",
            Self::Body => "BODY/G",
            Self::Face => "FACE/G",
        }
    }
    pub fn includes(self, morph: Morph) -> bool {
        let body = morph.region() == ShapeRegion::Body;
        match self {
            Self::All => true,
            Self::Body => body,
            Self::Face => !body,
        }
    }
    fn visible(self) -> impl Iterator<Item = Morph> {
        Morph::ALL.into_iter().filter(move |m| self.includes(*m))
    }
    pub fn first(self) -> Morph {
        self.visible().next().expect("nonempty shape group")
    }
    pub fn next_morph(self, current: Morph) -> Morph {
        if !self.includes(current) {
            return self.first();
        }
        self.visible()
            .skip_while(|&m| m != current)
            .nth(1)
            .unwrap_or_else(|| self.first())
    }
}
/// Keep the original 16-unit rows while possible; 19–25 shapes still
/// fit without running into the appearance controls below the list.
pub fn shape_row_pitch(count: usize) -> f32 {
    (300. / count.max(1) as f32).min(16.)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Select(Morph),
    Adjust(Morph, i16),
    ResetSelected,
    ToggleFine,
    ToggleShapeGroup,
    TogglePosePage,
    PreviousPosePage,
    MirrorPose,
    ResetPose,
    ResetJoint(Joint),
    AdjustJoint(Joint, i16),
    Cycle(Appearance),
    Preset(ProportionPreset),
    BodyPreset(ProportionPreset),
    FacePreset(FacePreset),
    PosePreset(PosePreset),
    ExpressionPreset(ExpressionPreset),
    MarkReference,
    ToggleComparison,
    Undo,
    Redo,
    Save,
    RecoveryCopy,
    Export,
    Reload,
    ExportRigged,
    ExportExpression,
    ExportCage,
    Zoom(i8),
    FrameFace(bool),
    FrameHand(bool),
    FrameFoot(bool),
    FrameLowerBody,
    ToggleProjection,
    CycleAngle,
    CycleLight,
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    size: [u32; 2],
    scale: f32,
    origin: [f32; 2],
    pose_page: usize,
    fine: bool,
    shape_group: ShapeGroup,
}

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl Rect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    fn contains(self, p: [f32; 2]) -> bool {
        p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h
    }
}
pub const POSE_PRESET_PAGE: usize = 6;
pub const POSE_PAGE_COUNT: usize = 7;
/// Move backwards without requiring six forward-page selections.
pub fn previous_pose_page(page: usize) -> usize {
    (page % POSE_PAGE_COUNT + POSE_PAGE_COUNT - 1) % POSE_PAGE_COUNT
}
/// Every pose layout and keyboard shortcut uses one stable joint range.
pub fn pose_range(page: usize) -> std::ops::Range<usize> {
    if page < 4 {
        (page * 5)..((page * 5 + 5).min(19))
    } else if page == 4 {
        19..23
    } else if page == 5 {
        23..Joint::ALL.len()
    } else if page == POSE_PRESET_PAGE {
        0..0
    } else {
        0..5
    }
}
fn controls(pose_page: usize, fine: bool, shape_group: ShapeGroup, f: impl FnMut(Rect, Command)) {
    let mut f = f;
    let shape_step = if fine { 1 } else { 100 };
    let pose_step = if fine { 1 } else { 150 };
    f(Rect::new(8., 10., 30., 22.), Command::FrameFoot(true));
    f(Rect::new(40., 10., 32., 22.), Command::FrameFoot(false));
    f(Rect::new(74., 10., 32., 22.), Command::FrameHand(true));
    f(Rect::new(108., 10., 32., 22.), Command::FrameHand(false));
    f(Rect::new(142., 10., 24., 22.), Command::FrameFace(false));
    f(Rect::new(8., 52., 68., 13.), Command::ToggleFine);
    f(Rect::new(79., 52., 66., 13.), Command::ToggleShapeGroup);
    f(Rect::new(150., 52., 66., 13.), Command::ResetSelected);
    f(Rect::new(190., 10., 26., 22.), Command::FrameFace(true));
    f(Rect::new(168., 10., 20., 22.), Command::FrameLowerBody);
    f(Rect::new(78., 706., 64., 16.), Command::CycleLight);
    f(Rect::new(146., 706., 70., 16.), Command::ToggleProjection);
    f(Rect::new(8., 742., 64., 16.), Command::MarkReference);
    f(Rect::new(76., 742., 64., 16.), Command::CycleAngle);
    f(Rect::new(144., 742., 72., 16.), Command::ToggleComparison);
    for i in 0..4 {
        let command = if shape_group == ShapeGroup::Face {
            Command::FacePreset(FacePreset::ALL[i])
        } else if shape_group == ShapeGroup::Body {
            Command::BodyPreset(ProportionPreset::ALL[i])
        } else {
            Command::Preset(ProportionPreset::ALL[i])
        };
        f(Rect::new(8. + 53. * i as f32, 36., 49., 16.), command);
    }
    let pitch = shape_row_pitch(shape_group.visible().count());
    for (i, m) in shape_group.visible().enumerate() {
        let y = 67. + i as f32 * pitch;
        f(Rect::new(8., y, 145., pitch), Command::Select(m));
        f(
            Rect::new(155., y, 31., pitch),
            Command::Adjust(m, -shape_step),
        );
        f(
            Rect::new(188., y, 28., pitch),
            Command::Adjust(m, shape_step),
        );
    }
    f(
        Rect::new(8., 498., 102., 30.),
        Command::Cycle(Appearance::Outfit),
    );
    f(
        Rect::new(114., 498., 54., 30.),
        Command::Cycle(Appearance::Hair),
    );
    f(
        Rect::new(172., 498., 44., 30.),
        Command::Cycle(Appearance::HairColor),
    );
    f(Rect::new(8., 532., 24., 16.), Command::PreviousPosePage);
    f(Rect::new(34., 532., 76., 16.), Command::TogglePosePage);
    f(Rect::new(114., 532., 49., 16.), Command::MirrorPose);
    f(Rect::new(167., 532., 49., 16.), Command::ResetPose);
    if pose_page == POSE_PRESET_PAGE {
        for (i, preset) in PosePreset::ALL.into_iter().enumerate() {
            f(
                Rect::new(
                    8. + 106. * (i % 2) as f32,
                    550. + 34. * (i / 2) as f32,
                    102.,
                    30.,
                ),
                Command::PosePreset(preset),
            );
        }
        for (i, preset) in ExpressionPreset::ALL.into_iter().enumerate() {
            f(
                Rect::new(
                    8. + 106. * (i % 2) as f32,
                    618. + 24. * (i / 2) as f32,
                    102.,
                    22.,
                ),
                Command::ExpressionPreset(preset),
            );
        }
    }
    for (i, j) in Joint::ALL[pose_range(pose_page)]
        .iter()
        .copied()
        .enumerate()
    {
        let y = 550. + i as f32 * 24.;
        f(Rect::new(8., y, 145., 22.), Command::ResetJoint(j));
        f(
            Rect::new(155., y, 31., 22.),
            Command::AdjustJoint(j, -pose_step),
        );
        f(
            Rect::new(188., y, 28., 22.),
            Command::AdjustJoint(j, pose_step),
        );
    }
    f(Rect::new(8., 672., 72., 30.), Command::ExportRigged);
    f(Rect::new(84., 672., 72., 30.), Command::ExportExpression);
    f(Rect::new(160., 672., 56., 30.), Command::ExportCage);
    for (x, appearance) in [
        (8., Appearance::Skin),
        (62., Appearance::TopColor),
        (114., Appearance::Eyes),
        (166., Appearance::BottomColor),
    ] {
        f(Rect::new(x, 368., 50., 26.), Command::Cycle(appearance));
    }
    for (x, command) in [
        (8., Command::Save),
        (62., Command::RecoveryCopy),
        (114., Command::Export),
        (166., Command::Reload),
    ] {
        f(Rect::new(x, 430., 50., 30.), command);
    }
    for (y, left, right) in [
        (396., Command::Undo, Command::Redo),
        (464., Command::Zoom(-1), Command::Zoom(1)),
    ] {
        f(Rect::new(8., y, 102., 30.), left);
        f(Rect::new(114., y, 102., 30.), right);
    }
}
impl Layout {
    pub fn new(size: [u32; 2]) -> Option<Self> {
        if size[0] == 0 || size[1] == 0 {
            return None;
        }
        let scale = (size[1] as f32 / H).min(size[0] as f32 / 480.).min(3.);
        Some(Self {
            size,
            scale,
            origin: [size[0] as f32 - W * scale, 0.],
            pose_page: 0,
            fine: false,
            shape_group: ShapeGroup::All,
        })
    }
    pub fn with_shape_group(mut self, group: ShapeGroup) -> Self {
        self.shape_group = group;
        self
    }
    pub fn with_pose_page(mut self, page: usize) -> Self {
        self.pose_page = if page < POSE_PAGE_COUNT { page } else { 0 };
        self
    }
    pub fn with_fine(mut self, fine: bool) -> Self {
        self.fine = fine;
        self
    }
    /// Width of the scene region adjacent to the panel, never behind it.
    pub fn viewport_width(self) -> u32 {
        self.origin[0].floor().max(1.) as u32
    }
    pub fn point(self, x: f32, y: f32) -> [f32; 2] {
        [
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
        ]
    }
    fn local(self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.origin[0]) / self.scale,
            (p[1] - self.origin[1]) / self.scale,
        ]
    }
    fn clip(self, x: f32, y: f32) -> [f32; 2] {
        let p = self.point(x, y);
        [
            (p[0] / self.size[0] as f32 * 2. - 1.).clamp(-1., 1.),
            (1. - p[1] / self.size[1] as f32 * 2.).clamp(-1., 1.),
        ]
    }
    pub fn command(self, point: [f32; 2]) -> Option<Command> {
        if !point.iter().all(|v| v.is_finite()) {
            return None;
        }
        let p = self.local(point);
        let mut hit = None;
        controls(self.pose_page, self.fine, self.shape_group, |rect, cmd| {
            if rect.contains(p) {
                hit = Some(cmd);
            }
        });
        hit
    }
}
pub fn contains(point: [f32; 2], layout: Layout) -> bool {
    Rect::new(0., 0., W, H).contains(layout.local(point))
}

// The 5x7 bit patterns are written here from scratch. The studio title uses
// the same glyphs as controls; no external fonts/text rasterizers are shipped.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        ':' => [0, 0, 4, 0, 4, 0, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        '*' => [0, 21, 14, 31, 14, 21, 0],
        ' ' => [0; 7],
        _ => [14, 17, 1, 6, 4, 0, 4],
    }
}
fn morph_label(m: Morph) -> &'static str {
    match m {
        Morph::Height => "HEIGHT",
        Morph::BodyMass => "BODY MASS",
        Morph::ShoulderWidth => "SHOULDERS",
        Morph::WaistWidth => "WAIST",
        Morph::HipWidth => "HIPS",
        Morph::HeadWidth => "HEAD WIDTH",
        Morph::JawWidth => "JAW WIDTH",
        Morph::ChinDepth => "CHIN DEPTH",
        Morph::NoseWidth => "NOSE WIDTH",
        Morph::EyeSpacing => "EYE SPACING",
        Morph::BrowHeight => "BROW HEIGHT",
        Morph::LegLength => "LEG LENGTH",
        Morph::NoseProjection => "NOSE PROJ",
        Morph::MouthWidth => "MOUTH WIDTH",
        Morph::EarProjection => "EAR PROJ",
        Morph::Smile => "SMILE",
        Morph::LipFullness => "LIP FULLNESS",
        Morph::ArmLength => "ARM LENGTH",
        Morph::ChestDepth => "CHEST DEPTH",
        Morph::JawOpening => "JAW OPEN",
        Morph::LidClosure => "LID CLOSE",
        Morph::NeckWidth => "NECK WIDTH",
        Morph::UpperArmGirth => "ARM GIRTH",
        Morph::ThighGirth => "THIGH GIRTH",
        Morph::EyeOpening => "EYE OPENING",
    }
}
struct Canvas<'a> {
    layout: Layout,
    v: &'a mut Vec<f32>,
}
impl Canvas<'_> {
    fn rect(&mut self, r: Rect, c: [f32; 3]) {
        let a = self.layout.clip(r.x, r.y);
        let b = self.layout.clip(r.x + r.w, r.y + r.h);
        for p in [a, [b[0], a[1]], b, a, b, [a[0], b[1]]] {
            self.v.extend_from_slice(&[p[0], p[1], c[0], c[1], c[2]]);
        }
    }
    fn button_text(&mut self, r: Rect, label: &str) {
        self.text(r.x + 6., r.y + 11., label, 1., TEXT, 15);
    }
    fn text(&mut self, x: f32, y: f32, s: &str, scale: f32, c: [f32; 3], max: usize) {
        for (i, ch) in s.chars().take(max).enumerate() {
            let rows = glyph(ch.to_ascii_uppercase());
            let mut row = 0;
            while row < rows.len() {
                let bits = rows[row];
                let mut end = row + 1;
                while end < rows.len() && rows[end] == bits {
                    end += 1;
                }
                // Merge identical adjacent rows and contiguous set pixels
                // without changing their covered area or color.
                let mut col = 0;
                while col < 5 {
                    if bits & (16 >> col) == 0 {
                        col += 1;
                        continue;
                    }
                    let first = col;
                    col += 1;
                    while col < 5 && bits & (16 >> col) != 0 {
                        col += 1;
                    }
                    self.rect(
                        Rect::new(
                            x + (i * 6 + first) as f32 * scale,
                            y + row as f32 * scale,
                            (col - first) as f32 * scale,
                            (end - row) as f32 * scale,
                        ),
                        c,
                    );
                }
                row = end;
            }
        }
    }
}
/// Append one tightly packed position/color vertex stream for one overlay draw.
pub fn build(
    layout: Layout,
    session: &Session,
    selected: Morph,
    status: &str,
    vertices: &mut Vec<f32>,
) {
    vertices.clear();
    let mut c = Canvas {
        layout,
        v: vertices,
    };
    c.rect(Rect::new(0., 0., W, H), [0.017, 0.026, 0.043]);
    c.rect(Rect::new(0., 0., 3., H), ACCENT);

    controls(
        layout.pose_page,
        layout.fine,
        layout.shape_group,
        |r, cmd| {
            let active = matches!(cmd,Command::Select(m) if m==selected)
                || matches!(cmd,Command::FrameFace(face) if session.inspection()==if face {formwright_render::Inspection::Face} else {formwright_render::Inspection::Body})
                || matches!(cmd,Command::FrameHand(left) if session.inspection()==if left {formwright_render::Inspection::LeftHand} else {formwright_render::Inspection::RightHand})
                || matches!(cmd,Command::FrameLowerBody if session.inspection()==formwright_render::Inspection::LowerBody)
                || matches!(cmd,Command::FrameFoot(left) if session.inspection()==if left {formwright_render::Inspection::LeftFoot} else {formwright_render::Inspection::RightFoot})
                || (cmd == Command::ToggleProjection && session.orthographic())
                || (cmd == Command::ToggleFine && layout.fine)
                || (cmd == Command::ToggleShapeGroup && layout.shape_group != ShapeGroup::All);
            c.rect(r, if active { [0.075, 0.18, 0.20] } else { TILE });
            let color = if active { ACCENT } else { TEXT };
            match cmd {
                Command::Select(m) => {
                    c.text(r.x + 4., r.y + 5., morph_label(m), 1., color, 16);
                    c.text(
                        r.x + 108.,
                        r.y + 5.,
                        &format!("{:+}", session.character().morph(m)),
                        1.,
                        TEXT,
                        6,
                    );
                }
                Command::Adjust(_, n) | Command::AdjustJoint(_, n) => c.text(
                    r.x + 10.,
                    r.y + (r.h - 10.5) * 0.5,
                    if n < 0 { "-" } else { "+" },
                    1.5,
                    TEXT,
                    1,
                ),
                Command::ToggleFine => c.text(
                    r.x + 4.,
                    r.y + 3.,
                    if layout.fine { "FINE/F" } else { "COARSE/F" },
                    1.,
                    color,
                    18,
                ),
                Command::ToggleShapeGroup => c.text(
                    r.x + 4.,
                    r.y + 3.,
                    layout.shape_group.label(),
                    1.,
                    color,
                    10,
                ),
                Command::ResetSelected => c.text(r.x + 4., r.y + 3., "RESET FIELD", 1., TEXT, 12),
                Command::MirrorPose => c.text(r.x + 3., r.y + 4., "MIRROR", 1., TEXT, 7),
                Command::ResetPose => c.text(r.x + 3., r.y + 4., "RESET", 1., TEXT, 7),
                Command::PreviousPosePage => c.text(r.x + 1., r.y + 4., "BACK", 0.85, ACCENT, 4),
                Command::TogglePosePage => c.text(
                    r.x + 5.,
                    r.y + 4.,
                    match layout.pose_page {
                        0 => "UPPER / P",
                        1 => "LOWER / P",
                        2 => "DISTAL / P",
                        3 => "HANDS / P",
                        4 => "GAZE/TWIST/P",
                        5 => "HIP/HEAD/P",
                        _ => "PRESETS / P",
                    },
                    1.,
                    ACCENT,
                    28,
                ),
                Command::ResetJoint(j) => {
                    let name = match j {
                        Joint::HeadYaw => "HEAD YAW",
                        Joint::HeadPitch => "HEAD PITCH",
                        Joint::HeadRoll => "HEAD ROLL",
                        Joint::LeftArmRaise => "L ARM",
                        Joint::RightArmRaise => "R ARM",
                        Joint::LeftElbowBend => "L ELBOW",
                        Joint::RightElbowBend => "R ELBOW",
                        Joint::SpineYaw => "SPINE YAW",
                        Joint::LeftHipFlex => "L HIP",
                        Joint::RightHipFlex => "R HIP",
                        Joint::LeftKneeBend => "L KNEE",
                        Joint::RightKneeBend => "R KNEE",
                        Joint::LeftWristFlex => "L WRIST",
                        Joint::RightWristFlex => "R WRIST",
                        Joint::LeftAnkleFlex => "L ANKLE",
                        Joint::RightAnkleFlex => "R ANKLE",
                        Joint::SpineBend => "SPINE BEND",
                        Joint::LeftFingerCurl => "L FINGERS",
                        Joint::RightFingerCurl => "R FINGERS",
                        Joint::LeftThumbCurl => "L THUMB",
                        Joint::RightThumbCurl => "R THUMB",
                        Joint::EyeYaw => "EYE YAW",
                        Joint::EyePitch => "EYE PITCH",
                        Joint::LeftForearmTwist => "L ARM TWIST",
                        Joint::RightForearmTwist => "R ARM TWIST",
                        Joint::LeftHipAbduction => "L HIP SPREAD",
                        Joint::RightHipAbduction => "R HIP SPREAD",
                    };
                    c.text(r.x + 4., r.y + 7., name, 1., color, 16);
                    c.text(
                        r.x + 108.,
                        r.y + 7.,
                        &format!("{:+.1}", f32::from(session.character().joint(j)) / 10.),
                        1.,
                        TEXT,
                        6,
                    );
                }
                Command::Cycle(Appearance::HairColor) => {
                    let color = session.character().appearance(Appearance::HairColor) as usize;
                    c.text(r.x + 3., r.y + 5., "COLOR", 1., TEXT, 6);
                    c.text(
                        r.x + 3.,
                        r.y + 17.,
                        ["AUTO", "DARK", "BROWN", "AUBURN", "BLOND", "SILVER"][color],
                        1.,
                        TEXT,
                        6,
                    );
                }
                Command::Cycle(kind @ (Appearance::TopColor | Appearance::BottomColor)) => {
                    let value = session.character().appearance(kind) as usize;
                    let label = if kind == Appearance::TopColor {
                        "TOP"
                    } else {
                        "PANTS"
                    };
                    c.text(r.x + 3., r.y + 5., label, 1., TEXT, 7);
                    c.text(
                        r.x + 3.,
                        r.y + 17.,
                        ["AUTO", "COAL", "IVORY", "MOSS", "RUST", "COBALT", "SAND"][value],
                        1.,
                        TEXT,
                        7,
                    );
                }
                Command::Cycle(kind) => {
                    let label = if kind == Appearance::Skin {
                        "SKIN"
                    } else if kind == Appearance::Eyes {
                        "EYES"
                    } else if kind == Appearance::Outfit {
                        "OUTFIT"
                    } else {
                        "HAIR"
                    };
                    let value = session.character().appearance(kind) + 1;
                    if matches!(kind, Appearance::Hair | Appearance::Skin | Appearance::Eyes) {
                        c.text(r.x + 3., r.y + 5., label, 1., TEXT, 6);
                        c.text(
                            r.x + 3.,
                            r.y + 17.,
                            &format!("{value} / {}", kind.count()),
                            1.,
                            TEXT,
                            8,
                        );
                    } else {
                        c.text(
                            r.x + 6.,
                            r.y + 11.,
                            &format!("{label} {value} / {}", kind.count()),
                            1.,
                            TEXT,
                            15,
                        );
                    }
                }
                Command::Preset(preset) => c.text(
                    r.x + 3.,
                    r.y + 4.,
                    match preset {
                        ProportionPreset::Balanced => "BASE",
                        ProportionPreset::Longline => "TALL",
                        ProportionPreset::Broad => "BROAD",
                        ProportionPreset::Compact => "COMPACT",
                    },
                    1.,
                    TEXT,
                    7,
                ),
                Command::BodyPreset(preset) => c.text(
                    r.x + 3.,
                    r.y + 4.,
                    match preset {
                        ProportionPreset::Balanced => "BASE/Q",
                        ProportionPreset::Longline => "TALL/W",
                        ProportionPreset::Broad => "BRD/E",
                        ProportionPreset::Compact => "CMP/R",
                    },
                    1.,
                    TEXT,
                    7,
                ),
                Command::FacePreset(preset) => c.text(
                    r.x + 3.,
                    r.y + 4.,
                    match preset {
                        FacePreset::Neutral => "NEUT/Q",
                        FacePreset::Soft => "SOFT/W",
                        FacePreset::Angular => "ANG/E",
                        FacePreset::Narrow => "NAR/R",
                    },
                    1.,
                    TEXT,
                    7,
                ),
                Command::PosePreset(preset) => c.button_text(
                    r,
                    match preset {
                        PosePreset::Neutral => "NEUTRAL / 5",
                        PosePreset::Relaxed => "RELAXED / 6",
                        PosePreset::OpenArms => "OPEN ARMS / 7",
                        PosePreset::Step => "STEP / 8",
                    },
                ),
                Command::ExpressionPreset(preset) => c.button_text(
                    r,
                    match preset {
                        ExpressionPreset::Neutral => "NEUTRAL F3",
                        ExpressionPreset::GentleSmile => "GENTLE SMILE",
                        ExpressionPreset::OpenMouth => "OPEN MOUTH",
                        ExpressionPreset::Blink => "BLINK",
                    },
                ),
                Command::MarkReference => c.text(r.x + 3., r.y + 4., "REF/F8", 1., TEXT, 10),
                Command::ToggleComparison => c.text(
                    r.x + 3.,
                    r.y + 4.,
                    if session.is_comparing() {
                        "CURRENT/F9"
                    } else {
                        "COMPARE/F9"
                    },
                    1.,
                    TEXT,
                    15,
                ),
                Command::CycleAngle => c.text(
                    r.x + 3.,
                    r.y + 4.,
                    match session.view_angle() {
                        Some(ViewAngle::Front) => "FRONT/V",
                        Some(ViewAngle::Left) => "LEFT/V",
                        Some(ViewAngle::Back) => "BACK/V",
                        Some(ViewAngle::Right) => "RIGHT/V",
                        None => "ORBIT/V",
                    },
                    1.,
                    TEXT,
                    10,
                ),
                Command::Undo => c.button_text(r, "UNDO / Z"),
                Command::Redo => c.button_text(r, "REDO / Y"),
                Command::Save => c.button_text(r, "SAVE/F5"),
                Command::RecoveryCopy => c.button_text(r, "COPY/F4"),
                Command::Export => c.button_text(r, "GLB/F6"),
                Command::Reload => c.button_text(r, "RELOAD"),
                Command::ExportRigged => c.button_text(r, "RIG/F7"),
                Command::ExportExpression => c.button_text(r, "FACE/F11"),
                Command::ExportCage => c.button_text(r, "CAGE/X"),
                Command::FrameFace(face) => c.text(
                    r.x + 1.,
                    r.y + 7.,
                    if face { "FACE" } else { "BODY" },
                    1.,
                    color,
                    5,
                ),
                Command::FrameLowerBody => c.text(r.x + 1., r.y + 7., "LEG", 1., color, 3),
                Command::FrameHand(left) => c.text(
                    r.x + 2.,
                    r.y + 7.,
                    if left { "L HND" } else { "R HND" },
                    1.,
                    color,
                    5,
                ),
                Command::FrameFoot(left) => c.text(
                    r.x + 3.,
                    r.y + 7.,
                    if left { "L FT" } else { "R FT" },
                    1.,
                    color,
                    4,
                ),
                Command::CycleLight => c.text(
                    r.x + 4.,
                    r.y + 4.,
                    match session.light() {
                        formwright_render::StudioLight::Studio => "STUDIO/S",
                        formwright_render::StudioLight::Soft => "SOFT/S",
                        formwright_render::StudioLight::Raking => "RAKE/S",
                    },
                    1.,
                    TEXT,
                    10,
                ),
                Command::ToggleProjection => c.text(
                    r.x + 4.,
                    r.y + 4.,
                    if session.orthographic() {
                        "ORTHO / O"
                    } else {
                        "PERSP / O"
                    },
                    1.,
                    color,
                    10,
                ),
                Command::Zoom(n) if n < 0 => c.button_text(r, "ZOOM IN / PGUP"),
                Command::Zoom(_) => c.button_text(r, "ZOOM OUT / PGDN"),
            }
        },
    );
    c.text(
        12.,
        712.,
        if session.is_comparing() && session.dirty() {
            "REF *"
        } else if session.is_comparing() {
            "REF"
        } else if session.dirty() {
            "* UNSAVED"
        } else {
            "READY"
        },
        1.,
        ACCENT,
        32,
    );
    c.text(12., 727., status, 1., TEXT, 32);
}
