//! Native editing session: model edits invalidate geometry; camera changes do not.
use formwright_engine::{
    Appearance, Character, Command, Editor, ExpressionPreset, FacePreset, Joint, Morph, PosePreset,
    ProportionPreset,
};
use formwright_render::{Camera, Inspection};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Adjust(Morph, i16),
    ResetMorph(Morph),
    AdjustJoint(Joint, i16),
    Cycle(Appearance),
    Preset(ProportionPreset),
    BodyPreset(ProportionPreset),
    FacePreset(FacePreset),
    PosePreset(PosePreset),
    ExpressionPreset(ExpressionPreset),
    MirrorPose,
    ResetPose,
    MarkReference,
    ToggleComparison,
    Undo,
    Redo,
    Orbit(f32, f32),
    Zoom(f32),
    FrameFace(bool),
    FrameHand(bool),
    FrameFoot(bool),
    FrameLowerBody,
    ToggleProjection,
    CycleAngle,
    CycleLight,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewAngle {
    Front,
    Left,
    Back,
    Right,
}
impl ViewAngle {
    fn yaw(self) -> f32 {
        match self {
            Self::Front => 0.,
            Self::Left => std::f32::consts::FRAC_PI_2,
            Self::Back => std::f32::consts::PI,
            Self::Right => 3. * std::f32::consts::FRAC_PI_2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub redraw: bool,
    pub geometry: bool,
}
pub struct Session {
    editor: Editor,
    saved: Character,
    source: Option<PathBuf>,
    camera: Camera,
    inspection: Inspection,
}
impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}
impl Session {
    pub fn new() -> Self {
        Self {
            editor: Editor::default(),
            saved: Character::default(),
            source: None,
            camera: Camera::default(),
            inspection: Inspection::Body,
        }
    }
    pub fn character(&self) -> &Character {
        self.editor.character()
    }
    pub fn rig_dimensions(&self) -> [u32; 4] {
        formwright_geometry::rig_dimensions_mm(self.character())
    }
    pub fn display_character(&self) -> &Character {
        self.editor.display_character()
    }
    pub fn is_comparing(&self) -> bool {
        self.editor.is_comparing()
    }
    pub fn camera(&self) -> Camera {
        self.camera.aim(self.inspection, self.display_character())
    }
    pub fn view_angle(&self) -> Option<ViewAngle> {
        if self.camera.pitch != 0. {
            return None;
        }
        [
            ViewAngle::Front,
            ViewAngle::Left,
            ViewAngle::Back,
            ViewAngle::Right,
        ]
        .into_iter()
        .find(|angle| self.camera.yaw == angle.yaw())
    }
    pub fn light(&self) -> formwright_render::StudioLight {
        self.camera.light
    }
    pub fn orthographic(&self) -> bool {
        self.camera.orthographic
    }
    pub fn face_view(&self) -> bool {
        self.inspection == Inspection::Face
    }
    pub fn inspection(&self) -> Inspection {
        self.inspection
    }
    pub fn dirty(&self) -> bool {
        self.character() != &self.saved
    }
    pub fn apply(&mut self, action: Action) -> Change {
        let changed = match action {
            Action::Adjust(m, delta) => {
                let next = self
                    .character()
                    .morph(m)
                    .saturating_add(delta)
                    .clamp(-1000, 1000);
                self.editor
                    .apply(Command::SetMorph(m, next))
                    .expect("bounded morph")
            }
            Action::ResetMorph(m) => self
                .editor
                .apply(Command::SetMorph(m, 0))
                .expect("zero morph"),
            Action::AdjustJoint(joint, delta) => {
                let (lo, hi) = joint.range();
                let next = self
                    .character()
                    .joint(joint)
                    .saturating_add(delta)
                    .clamp(lo, hi);
                self.editor
                    .apply(Command::SetJoint(joint, next))
                    .expect("bounded joint")
            }
            Action::Cycle(kind) => {
                let next = (self.character().appearance(kind) + 1) % kind.count();
                self.editor
                    .apply(Command::SetAppearance(kind, next))
                    .expect("bounded palette")
            }
            Action::Preset(preset) => self.editor.apply_preset(preset),
            Action::BodyPreset(preset) => self.editor.apply_body_preset(preset),
            Action::FacePreset(preset) => self.editor.apply_face_preset(preset),
            Action::PosePreset(preset) => self.editor.apply_pose_preset(preset),
            Action::ExpressionPreset(preset) => self.editor.apply_expression_preset(preset),
            Action::MirrorPose => self.editor.mirror_pose(),
            Action::ResetPose => self.editor.reset_pose(),
            Action::MarkReference => {
                let was_comparing = self.editor.is_comparing();
                let changed = self.editor.mark_reference();
                return Change {
                    redraw: changed,
                    geometry: was_comparing,
                };
            }
            Action::ToggleComparison => self.editor.toggle_comparison(),
            Action::Undo => self.editor.undo(),
            Action::Redo => self.editor.redo(),
            Action::Orbit(yaw, pitch) => {
                if !yaw.is_finite() || !pitch.is_finite() {
                    return Change::default();
                }
                let previous = (self.camera.yaw, self.camera.pitch);
                self.camera.yaw = (self.camera.yaw + yaw.rem_euclid(std::f32::consts::TAU))
                    .rem_euclid(std::f32::consts::TAU);
                self.camera.pitch = (self.camera.pitch + pitch).clamp(-1.45, 1.45);
                return Change {
                    redraw: previous != (self.camera.yaw, self.camera.pitch),
                    geometry: false,
                };
            }
            Action::FrameFace(face) => {
                return self.frame(if face {
                    Inspection::Face
                } else {
                    Inspection::Body
                });
            }
            Action::FrameHand(left) => {
                return self.frame(if left {
                    Inspection::LeftHand
                } else {
                    Inspection::RightHand
                });
            }
            Action::FrameFoot(left) => {
                return self.frame(if left {
                    Inspection::LeftFoot
                } else {
                    Inspection::RightFoot
                });
            }
            Action::FrameLowerBody => return self.frame(Inspection::LowerBody),
            Action::CycleAngle => {
                let angle = match self.view_angle() {
                    Some(ViewAngle::Front) => ViewAngle::Left,
                    Some(ViewAngle::Left) => ViewAngle::Back,
                    Some(ViewAngle::Back) => ViewAngle::Right,
                    Some(ViewAngle::Right) | None => ViewAngle::Front,
                };
                self.camera.yaw = angle.yaw();
                self.camera.pitch = 0.;
                return Change {
                    redraw: true,
                    geometry: false,
                };
            }
            Action::CycleLight => {
                self.camera.light = self.camera.light.next();
                return Change {
                    redraw: true,
                    geometry: false,
                };
            }
            Action::ToggleProjection => {
                self.camera.orthographic = !self.camera.orthographic;
                return Change {
                    redraw: true,
                    geometry: false,
                };
            }
            Action::Zoom(delta) => {
                if !delta.is_finite() {
                    return Change::default();
                }
                let previous = self.camera.distance;
                self.camera.distance = (previous + delta).clamp(0.18, 8.0);
                return Change {
                    redraw: previous != self.camera.distance,
                    geometry: false,
                };
            }
        };
        Change {
            redraw: changed,
            geometry: changed,
        }
    }
    fn frame(&mut self, view: Inspection) -> Change {
        let before = self.camera();
        let previous = self.inspection;
        self.inspection = view;
        self.camera = Camera {
            distance: view.distance(),
            orthographic: self.camera.orthographic,
            light: self.camera.light,
            ..Camera::default()
        };
        Change {
            redraw: previous != view || before != self.camera(),
            geometry: false,
        }
    }
    /// Copy a validated source pose without replacing the working document
    /// or its saved baseline; a changed pose is one undoable geometry edit.
    pub fn copy_pose_from(&mut self, path: &Path) -> Result<Change, formwright_storage::Error> {
        let source = formwright_storage::load(path)?;
        let changed = self.editor.copy_pose(&source);
        Ok(Change {
            redraw: changed,
            geometry: changed,
        })
    }
    /// Copy a validated source expression without replacing the working document
    /// or its saved baseline; a changed expression is one undoable geometry edit.
    pub fn copy_expression_from(
        &mut self,
        path: &Path,
    ) -> Result<Change, formwright_storage::Error> {
        let source = formwright_storage::load(path)?;
        let changed = self.editor.copy_expression(&source);
        Ok(Change {
            redraw: changed,
            geometry: changed,
        })
    }
    /// Copy only a validated source's body or structural face fields.
    /// Keep the destination save baseline and create one history step.
    pub fn copy_shape_from(
        &mut self,
        path: &Path,
        region: formwright_engine::ShapeRegion,
    ) -> Result<Change, formwright_storage::Error> {
        let source = formwright_storage::load(path)?;
        let changed = self.editor.copy_shape(&source, region);
        Ok(Change {
            redraw: changed,
            geometry: changed,
        })
    }
    pub fn reload(&mut self, path: &Path) -> Result<(), formwright_storage::Error> {
        let character = formwright_storage::load(path)?;
        self.saved = character.clone();
        self.editor = Editor::new(character);
        self.source = Some(path.to_owned());
        Ok(())
    }
    /// Prepare an external saved revision without discarding the active
    /// editor. Dirty documents are refused; the caller can upload the
    /// replacement geometry before swapping the two sessions.
    pub fn prepare_reload(&self, path: &Path) -> Result<Option<Self>, formwright_storage::Error> {
        if self.dirty() {
            return Ok(None);
        }
        let character = formwright_storage::load(path)?;
        Ok(Some(Self {
            saved: character.clone(),
            editor: Editor::new(character),
            source: Some(path.to_owned()),
            camera: self.camera,
            inspection: self.inspection,
        }))
    }
    /// Write the current working character to a separate, unused recovery
    /// file. The active project and saved baseline never change.
    pub fn save_recovery_copy(&self, path: &Path) -> Result<PathBuf, formwright_storage::Error> {
        use formwright_storage::Error;
        if path.file_name().is_none() {
            return Err(Error::InvalidFile);
        }
        for n in 1..=100 {
            let copy = path.with_extension(format!("recovery-{n}.formwright"));
            match formwright_storage::save(&copy, None, self.character()) {
                Ok(()) => return Ok(copy),
                Err(Error::Conflict | Error::Busy | Error::InvalidFile) => continue,
                Err(error) => return Err(error),
            }
        }
        Err(Error::Conflict)
    }
    pub fn save(&mut self, path: &Path) -> Result<(), formwright_storage::Error> {
        let expected = (self.source.as_deref() == Some(path)).then_some(&self.saved);
        formwright_storage::save(path, expected, self.character())?;
        self.saved = self.character().clone();
        self.source = Some(path.to_owned());
        Ok(())
    }
    pub fn export(&self, path: &Path) -> io::Result<()> {
        Self::publish_glb(path, formwright_geometry::character_glb(self.character()))
    }
    pub fn export_rigged(&self, path: &Path) -> io::Result<()> {
        Self::publish_glb(
            path,
            formwright_geometry::rigged_character_glb(self.character()),
        )
    }
    pub fn export_expression(&self, path: &Path) -> io::Result<()> {
        Self::publish_glb(
            path,
            formwright_geometry::expression_rigged_character_glb(self.character()),
        )
    }
    pub fn export_cage_morph(&self, path: &Path, field: Morph) -> io::Result<()> {
        Self::publish_glb(
            path,
            formwright_geometry::body_morph_glb(self.character(), field),
        )
    }
    fn publish_glb(path: &Path, bytes: Option<Vec<u8>>) -> io::Result<()> {
        let bytes = bytes.ok_or_else(|| io::Error::other("character geometry invalid"))?;
        use io::Write;
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut staging = path.as_os_str().to_os_string();
        staging.push(format!(
            ".{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let staging = PathBuf::from(staging);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)?;
        let prepared = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = prepared.and_then(|()| fs::hard_link(&staging, path));
        let _ = fs::remove_file(staging);
        result
    }
}

pub mod panel;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_geometry_is_rejected_before_writing_any_file() {
        let result = Session::publish_glb(Path::new("not-a-real-output.glb"), None);
        assert_eq!(
            result.unwrap_err().to_string(),
            "character geometry invalid"
        );
    }
}
