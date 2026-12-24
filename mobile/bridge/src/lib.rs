//! Native mobile ABI. Domain validation and history stay in the Rust engine.
//! Handles are uniquely owned and must be used on one serialized host thread.
use formwright_engine::{
    Appearance, Character, Command, Editor, ExpressionPreset, FacePreset, Joint, Morph,
    PROJECT_BYTES, PosePreset, ProportionPreset,
};
use std::{ptr, slice};
mod preview;

pub struct Model(Editor);
pub struct Blob(Vec<u8>);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandTarget {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[unsafe(no_mangle)]
pub extern "C" fn fw_abi_version() -> u32 {
    2
}
#[unsafe(no_mangle)]
pub extern "C" fn fw_morph_region(index: u32) -> i32 {
    Morph::ALL
        .get(index as usize)
        .map_or(-1, |m| m.region() as i32)
}
#[unsafe(no_mangle)]
pub extern "C" fn fw_joint_region(index: u32) -> i32 {
    Joint::ALL
        .get(index as usize)
        .map_or(-1, |joint| joint.region() as i32)
}
#[unsafe(no_mangle)]
pub extern "C" fn fw_max_project_bytes() -> usize {
    PROJECT_BYTES
}
#[unsafe(no_mangle)]
pub extern "C" fn fw_new() -> *mut Model {
    Box::into_raw(Box::new(Model(Editor::default())))
}

/// # Safety
/// Null or a live uniquely owned model returned by fw_new. Do not reuse it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_free(model: *mut Model) {
    if !model.is_null() {
        // SAFETY: caller transfers the unique allocation back once.
        drop(unsafe { Box::from_raw(model) });
    }
}

/// # Safety
/// Null or a live model, with no concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_get(model: *const Model, kind: u32, index: u32) -> i32 {
    // SAFETY: borrowed only for this call by the serialized owner.
    let Some(model) = (unsafe { model.as_ref() }) else {
        return i32::MIN;
    };
    let c = model.0.character();
    match kind {
        0 => Morph::ALL
            .get(index as usize)
            .map(|&k| i32::from(c.morph(k))),
        1 => Appearance::ALL
            .get(index as usize)
            .map(|&k| i32::from(c.appearance(k))),
        2 => Joint::ALL
            .get(index as usize)
            .map(|&k| i32::from(c.joint(k))),
        _ => None,
    }
    .unwrap_or(i32::MIN)
}

/// # Safety
/// Null or a live model, with no concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_rig_dimension(model: *const Model, index: u32) -> i32 {
    // SAFETY: borrowed only for this call by the serialized owner.
    let Some(model) = (unsafe { model.as_ref() }) else {
        return i32::MIN;
    };
    formwright_geometry::rig_dimensions_mm(model.0.character())
        .get(index as usize)
        .map_or(i32::MIN, |&v| v as i32)
}

fn command(kind: u32, index: u32, value: i32) -> Option<Command> {
    Some(match kind {
        0 => Command::SetMorph(*Morph::ALL.get(index as usize)?, i16::try_from(value).ok()?),
        1 => Command::SetAppearance(
            *Appearance::ALL.get(index as usize)?,
            u8::try_from(value).ok()?,
        ),
        2 => Command::SetJoint(*Joint::ALL.get(index as usize)?, i16::try_from(value).ok()?),
        _ => return None,
    })
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_set(model: *mut Model, kind: u32, index: u32, value: i32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(command) = command(kind, index, value) else {
        return -1;
    };
    model.0.apply(command).map_or(-1, i32::from)
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_preset(model: *mut Model, index: u32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(&preset) = ProportionPreset::ALL.get(index as usize) else {
        return -1;
    };
    i32::from(model.0.apply_preset(preset))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_body_preset(model: *mut Model, index: u32) -> i32 {
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(&preset) = ProportionPreset::ALL.get(index as usize) else {
        return -1;
    };
    i32::from(model.0.apply_body_preset(preset))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_face_preset(model: *mut Model, index: u32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(&preset) = FacePreset::ALL.get(index as usize) else {
        return -1;
    };
    i32::from(model.0.apply_face_preset(preset))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_expression_preset(model: *mut Model, index: u32) -> i32 {
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(&preset) = ExpressionPreset::ALL.get(index as usize) else {
        return -1;
    };
    i32::from(model.0.apply_expression_preset(preset))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_pose_preset(model: *mut Model, index: u32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let Some(&preset) = PosePreset::ALL.get(index as usize) else {
        return -1;
    };
    i32::from(model.0.apply_pose_preset(preset))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
/// Operation 0 marks, 1 toggles, 2 queries comparison. Unknown operations fail.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_reference(model: *mut Model, operation: u32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    match operation {
        0 => i32::from(model.0.mark_reference()),
        1 => i32::from(model.0.toggle_comparison()),
        2 => i32::from(model.0.is_comparing()),
        _ => -1,
    }
}

/// # Safety
/// Null or a live model, with no concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_face_view_target(model: *const Model) -> f32 {
    // SAFETY: serialized caller keeps the live model owned throughout.
    let Some(model) = (unsafe { model.as_ref() }) else {
        return f32::NAN;
    };
    formwright_geometry::face_view_target(model.0.display_character())
}

/// # Safety
/// Null or a live model, with no concurrent access. Side 0 is left, 1 right.
/// Invalid inputs return three NaNs. The result is a value, not a borrowed pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_hand_view_target(model: *const Model, side: u32) -> HandTarget {
    // SAFETY: serialized caller keeps the live model owned throughout.
    let xyz = match (unsafe { model.as_ref() }, side) {
        (Some(model), 0 | 1) => {
            formwright_geometry::hand_view_target(model.0.display_character(), side == 0)
        }
        _ => [f32::NAN; 3],
    };
    let [x, y, z] = xyz;
    HandTarget { x, y, z }
}

/// # Safety
/// Null or a live model, with no concurrent access. Side 0 is left, 1 right.
/// Invalid inputs return three NaNs. The result is a value, not a borrowed pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_foot_view_target(model: *const Model, side: u32) -> HandTarget {
    // SAFETY: serialized caller keeps the live model owned throughout.
    let xyz = match (unsafe { model.as_ref() }, side) {
        (Some(model), 0 | 1) => {
            formwright_geometry::foot_view_target(model.0.display_character(), side == 0)
        }
        _ => [f32::NAN; 3],
    };
    let [x, y, z] = xyz;
    HandTarget { x, y, z }
}

/// # Safety
/// Null or a live model with no concurrent access. Null returns three NaNs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_lower_body_view_target(model: *const Model) -> HandTarget {
    // SAFETY: serialized caller keeps the live model owned throughout.
    let [x, y, z] = match unsafe { model.as_ref() } {
        Some(model) => formwright_geometry::lower_body_view_target(model.0.display_character()),
        None => [f32::NAN; 3],
    };
    HandTarget { x, y, z }
}

/// # Safety
/// Null or a live model with exclusive access. 0 mirrors, 1 resets.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_pose_tool(model: *mut Model, operation: u32) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    match operation {
        0 => i32::from(model.0.mirror_pose()),
        1 => i32::from(model.0.reset_pose()),
        _ => -1,
    }
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_undo(model: *mut Model) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    unsafe { model.as_mut() }.map_or(-1, |m| i32::from(m.0.undo()))
}

/// # Safety
/// Null or a live model, with exclusive access for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_redo(model: *mut Model) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    unsafe { model.as_mut() }.map_or(-1, |m| i32::from(m.0.redo()))
}

/// # Safety
/// Null or a live model with exclusive access; for a non-null bytes pointer
/// and accepted length, bytes must be readable for len and not alias the model.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_restore(model: *mut Model, bytes: *const u8, len: usize) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    if bytes.is_null() || len == 0 || len > PROJECT_BYTES {
        return -1;
    }
    // SAFETY: caller guarantees a readable nonaliasing buffer; size is bounded.
    let Ok(character) = Character::decode(unsafe { slice::from_raw_parts(bytes, len) }) else {
        return -1;
    };
    model.0 = Editor::new(character);
    1
}

/// Import only the decoded pose as one undoable edit. Invalid=-1,
/// unchanged=0, changed=1.
/// # Safety
/// Null or a live model with exclusive access; accepted non-null bytes
/// must be readable for len and not alias the model.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_copy_pose(model: *mut Model, bytes: *const u8, len: usize) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    if bytes.is_null() || len == 0 || len > PROJECT_BYTES {
        return -1;
    }
    // SAFETY: caller guarantees a readable nonaliasing buffer; size is bounded.
    let Ok(character) = Character::decode(unsafe { slice::from_raw_parts(bytes, len) }) else {
        return -1;
    };
    i32::from(model.0.copy_pose(&character))
}

/// Import only the decoded expression as one undoable edit. Invalid=-1,
/// unchanged=0, changed=1.
/// # Safety
/// Null or a live model with exclusive access; accepted non-null bytes
/// must be readable for len and not alias the model.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_copy_expression(
    model: *mut Model,
    bytes: *const u8,
    len: usize,
) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    if bytes.is_null() || len == 0 || len > PROJECT_BYTES {
        return -1;
    }
    // SAFETY: caller guarantees a readable nonaliasing buffer; size is bounded.
    let Ok(character) = Character::decode(unsafe { slice::from_raw_parts(bytes, len) }) else {
        return -1;
    };
    i32::from(model.0.copy_expression(&character))
}

/// Transfer only body (0) or structural face (1) shape. Invalid=-1,
/// unchanged=0, changed=1.
/// # Safety
/// Null or a live model with exclusive access; accepted non-null bytes
/// must be readable for len and not alias the model.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_copy_shape(
    model: *mut Model,
    bytes: *const u8,
    len: usize,
    region: u32,
) -> i32 {
    // SAFETY: caller guarantees exclusive access.
    let Some(model) = (unsafe { model.as_mut() }) else {
        return -1;
    };
    let region = match region {
        0 => formwright_engine::ShapeRegion::Body,
        1 => formwright_engine::ShapeRegion::Face,
        _ => return -1,
    };
    if bytes.is_null() || len == 0 || len > PROJECT_BYTES {
        return -1;
    }
    // SAFETY: caller guarantees a readable nonaliasing buffer; size is bounded.
    let Ok(character) = Character::decode(unsafe { slice::from_raw_parts(bytes, len) }) else {
        return -1;
    };
    i32::from(model.0.copy_shape(&character, region))
}

/// # Safety
/// Null or a live model, with no concurrent access. The result is independently owned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_export(model: *const Model, kind: u32) -> *mut Blob {
    // SAFETY: caller guarantees a live read-only handle.
    let Some(model) = (unsafe { model.as_ref() }) else {
        return ptr::null_mut();
    };
    let c = model.0.character();
    let bytes = match kind {
        0 => Some(c.encode()),
        1 => formwright_geometry::character_glb(c),
        2 => formwright_geometry::rigged_character_glb(c),
        3 => preview::character_packet(model.0.display_character()),
        5 => formwright_geometry::expression_rigged_character_glb(c),
        _ => None,
    };
    bytes.map_or(ptr::null_mut(), |b| Box::into_raw(Box::new(Blob(b))))
}

/// Export an unposed fixed-index rest cage with two targets for a shape field.
/// # Safety
/// Null or a live model, with no concurrent access. The result is independently owned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_export_cage(model: *const Model, index: u32) -> *mut Blob {
    // SAFETY: caller guarantees a live read-only handle.
    let Some(model) = (unsafe { model.as_ref() }) else {
        return ptr::null_mut();
    };
    let Some(&field) = Morph::ALL.get(index as usize) else {
        return ptr::null_mut();
    };
    formwright_geometry::body_morph_glb(model.0.character(), field)
        .map_or(ptr::null_mut(), |b| Box::into_raw(Box::new(Blob(b))))
}

/// # Safety
/// Null or a live blob returned by fw_export or fw_export_cage. Pointer is valid until blob is freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_blob_data(blob: *const Blob) -> *const u8 {
    // SAFETY: caller guarantees live ownership.
    unsafe { blob.as_ref() }.map_or(ptr::null(), |b| b.0.as_ptr())
}

/// # Safety
/// Null or a live blob returned by fw_export or fw_export_cage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_blob_len(blob: *const Blob) -> usize {
    // SAFETY: caller guarantees live ownership.
    unsafe { blob.as_ref() }.map_or(0, |b| b.0.len())
}

/// # Safety
/// Null or a live uniquely owned blob returned by fw_export or fw_export_cage. Free exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_blob_free(blob: *mut Blob) {
    if !blob.is_null() {
        // SAFETY: caller transfers the unique allocation back once.
        drop(unsafe { Box::from_raw(blob) });
    }
}

#[cfg(test)]
mod tests;
