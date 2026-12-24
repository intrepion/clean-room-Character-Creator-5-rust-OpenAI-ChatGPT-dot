//! Browser editing adapter. Domain data and canonical files are shared with
//! native clients; only presentation and browser storage live in JavaScript.
use formwright_engine::{
    Appearance, Character, Command, Editor, ExpressionPreset, FacePreset, Joint, Morph, PosePreset,
    ProportionPreset,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[derive(Default)]
pub struct BrowserModel {
    editor: Editor,
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl BrowserModel {
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(constructor))]
    pub fn new() -> Self {
        Self::default()
    }
    /// Bound untrusted browser reads using the shared canonical file limit.
    pub fn project_max_bytes(&self) -> u32 {
        formwright_engine::PROJECT_BYTES as u32
    }
    /// Working-character rest rig measurements in millimetres.
    pub fn rig_dimensions(&self) -> Vec<u32> {
        formwright_geometry::rig_dimensions_mm(self.editor.character()).to_vec()
    }
    pub fn morph_region(&self, index: u32) -> i32 {
        Morph::ALL
            .get(index as usize)
            .map_or(-1, |m| m.region() as i32)
    }
    pub fn morph(&self, index: u32) -> i32 {
        Morph::ALL
            .get(index as usize)
            .map_or(i32::MIN, |&m| i32::from(self.editor.character().morph(m)))
    }
    pub fn appearance(&self, index: u32) -> i32 {
        Appearance::ALL.get(index as usize).map_or(i32::MIN, |&a| {
            i32::from(self.editor.character().appearance(a))
        })
    }
    pub fn set_morph(&mut self, index: u32, value: i32) -> bool {
        let (Some(&kind), Ok(value)) = (Morph::ALL.get(index as usize), i16::try_from(value))
        else {
            return false;
        };
        self.editor
            .apply(Command::SetMorph(kind, value))
            .unwrap_or(false)
    }
    pub fn set_appearance(&mut self, index: u32, value: i32) -> bool {
        let (Some(&kind), Ok(value)) = (Appearance::ALL.get(index as usize), u8::try_from(value))
        else {
            return false;
        };
        self.editor
            .apply(Command::SetAppearance(kind, value))
            .unwrap_or(false)
    }
    pub fn joint_region(&self, index: u32) -> i32 {
        Joint::ALL
            .get(index as usize)
            .map_or(-1, |joint| joint.region() as i32)
    }
    pub fn joint(&self, index: u32) -> i32 {
        Joint::ALL
            .get(index as usize)
            .map_or(i32::MIN, |&j| i32::from(self.editor.character().joint(j)))
    }
    pub fn set_joint(&mut self, index: u32, value: i32) -> bool {
        let (Some(&joint), Ok(value)) = (Joint::ALL.get(index as usize), i16::try_from(value))
        else {
            return false;
        };
        self.editor
            .apply(Command::SetJoint(joint, value))
            .unwrap_or(false)
    }
    pub fn preset(&mut self, index: u32) -> bool {
        ProportionPreset::ALL
            .get(index as usize)
            .is_some_and(|&preset| self.editor.apply_preset(preset))
    }
    pub fn body_preset(&mut self, index: u32) -> bool {
        ProportionPreset::ALL
            .get(index as usize)
            .is_some_and(|&preset| self.editor.apply_body_preset(preset))
    }
    pub fn face_preset(&mut self, index: u32) -> bool {
        FacePreset::ALL
            .get(index as usize)
            .is_some_and(|&preset| self.editor.apply_face_preset(preset))
    }
    pub fn expression_preset(&mut self, index: u32) -> bool {
        ExpressionPreset::ALL
            .get(index as usize)
            .is_some_and(|&preset| self.editor.apply_expression_preset(preset))
    }
    pub fn pose_preset(&mut self, index: u32) -> bool {
        PosePreset::ALL
            .get(index as usize)
            .is_some_and(|&preset| self.editor.apply_pose_preset(preset))
    }
    pub fn is_comparing(&self) -> bool {
        self.editor.is_comparing()
    }
    pub fn mirror_pose(&mut self) -> bool {
        self.editor.mirror_pose()
    }
    /// Import only the pose: invalid=-1, identical=0, changed=1.
    pub fn copy_pose(&mut self, bytes: &[u8]) -> i32 {
        let Ok(source) = Character::decode(bytes) else {
            return -1;
        };
        i32::from(self.editor.copy_pose(&source))
    }
    /// Copy only the three expression morphs: invalid=-1, identical=0, changed=1.
    pub fn copy_expression(&mut self, bytes: &[u8]) -> i32 {
        let Ok(source) = Character::decode(bytes) else {
            return -1;
        };
        i32::from(self.editor.copy_expression(&source))
    }
    /// Copy only the requested body or structural face shape.
    pub fn copy_shape(&mut self, bytes: &[u8], region: u32) -> i32 {
        let region = match region {
            0 => formwright_engine::ShapeRegion::Body,
            1 => formwright_engine::ShapeRegion::Face,
            _ => return -1,
        };
        let Ok(source) = Character::decode(bytes) else {
            return -1;
        };
        i32::from(self.editor.copy_shape(&source, region))
    }
    pub fn reset_pose(&mut self) -> bool {
        self.editor.reset_pose()
    }
    pub fn mark_reference(&mut self) -> bool {
        self.editor.mark_reference()
    }
    pub fn toggle_comparison(&mut self) -> bool {
        self.editor.toggle_comparison()
    }
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }
    pub fn redo(&mut self) -> bool {
        self.editor.redo()
    }
    pub fn snapshot(&self) -> Vec<u8> {
        self.editor.character().encode()
    }
    pub fn restore(&mut self, bytes: &[u8]) -> bool {
        let Ok(character) = Character::decode(bytes) else {
            return false;
        };
        self.editor = Editor::new(character);
        true
    }
    pub fn rigged_glb(&self) -> Vec<u8> {
        formwright_geometry::rigged_character_glb(self.editor.character()).unwrap_or_default()
    }
    pub fn expression_glb(&self) -> Vec<u8> {
        formwright_geometry::expression_rigged_character_glb(self.editor.character())
            .unwrap_or_default()
    }
    /// Separate unposed, unclothed rest cage; no edits to the project.
    pub fn cage_morph_glb(&self, index: u32) -> Vec<u8> {
        Morph::ALL
            .get(index as usize)
            .map_or_else(Vec::new, |&field| {
                formwright_geometry::body_morph_glb(self.editor.character(), field)
                    .unwrap_or_default()
            })
    }
    pub fn glb(&self) -> Vec<u8> {
        formwright_geometry::character_glb(self.editor.character()).unwrap_or_default()
    }
}

#[cfg(target_arch = "wasm32")]
mod studio;
#[cfg(target_arch = "wasm32")]
pub use studio::BrowserStudio;
