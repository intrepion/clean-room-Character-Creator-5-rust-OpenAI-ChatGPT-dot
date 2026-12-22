use super::*;
use formwright_engine::{Appearance, Character, Command, Editor, Joint, Morph};
use std::{ptr, slice};

unsafe fn bytes(blob: *mut Blob) -> Vec<u8> {
    assert!(!blob.is_null());
    // SAFETY: the blob is live and immutable until freed below.
    unsafe {
        let bytes = slice::from_raw_parts(fw_blob_data(blob), fw_blob_len(blob)).to_vec();
        fw_blob_free(blob);
        bytes
    }
}

#[test]
fn exact_shared_model_and_exports() {
    // SAFETY: this one thread uniquely owns the allocated model and blobs.
    unsafe {
        assert_eq!(fw_abi_version(), 1);
        assert_eq!(fw_max_project_bytes(), formwright_engine::PROJECT_BYTES);
        let m = fw_new();
        assert_eq!(fw_get(m, 0, 0), 0);
        assert_eq!(fw_set(m, 0, 0, 350), 1);
        assert_eq!(fw_set(m, 1, 0, 4), 1);
        assert_eq!(fw_set(m, 2, 3, 450), 1);
        assert_eq!(fw_get(m, 0, 0), 350);
        assert_eq!(fw_get(m, 1, 0), 4);
        assert_eq!(fw_get(m, 2, 3), 450);
        let mut expected = Editor::default();
        for c in [
            Command::SetMorph(Morph::Height, 350),
            Command::SetAppearance(Appearance::Skin, 4),
            Command::SetJoint(Joint::LeftElbowBend, 450),
        ] {
            assert!(expected.apply(c).unwrap());
        }
        let saved = bytes(fw_export(m, 0));
        assert_eq!(saved, expected.character().encode());
        assert_eq!(
            bytes(fw_export(m, 1)),
            formwright_geometry::character_glb(expected.character()).unwrap()
        );
        assert_eq!(
            bytes(fw_export(m, 2)),
            formwright_geometry::rigged_character_glb(expected.character()).unwrap()
        );
        assert_eq!(fw_undo(m), 1);
        assert_eq!(fw_get(m, 2, 3), 0);
        assert_eq!(fw_redo(m), 1);
        assert_eq!(fw_get(m, 2, 3), 450);
        let second = fw_new();
        assert_eq!(fw_restore(second, saved.as_ptr(), saved.len()), 1);
        assert_eq!(bytes(fw_export(second, 0)), saved);
        assert_eq!(fw_undo(second), 0);
        fw_free(second);
        fw_free(m);
    }
}

#[test]
fn invalid_inputs_preserve_model_and_history() {
    // SAFETY: valid handles or documented nulls, bounded valid input buffers.
    unsafe {
        let m = fw_new();
        let n = ptr::null_mut();
        assert_eq!(fw_get(n, 0, 0), i32::MIN);
        assert_eq!(fw_set(n, 0, 0, 5), -1);
        assert_eq!(fw_undo(n), -1);
        assert_eq!(fw_redo(n), -1);
        assert!(fw_export(n, 0).is_null());
        let mut corrupt = Character::default().encode();
        corrupt[0] ^= 1;
        assert_eq!(fw_restore(n, corrupt.as_ptr(), corrupt.len()), -1);
        assert_eq!(fw_restore(m, ptr::null(), 1), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), 0), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), corrupt.len()), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), usize::MAX), -1);
        for (kind, index, value) in [
            (9, 0, 0),
            (0, 99, 0),
            (1, 99, 0),
            (2, 99, 0),
            (0, 0, 1001),
            (0, 0, i32::MAX),
            (1, 0, -1),
            (1, 0, 255),
            (2, 3, -1),
            (2, 0, i32::MIN),
        ] {
            assert_eq!(fw_set(m, kind, index, value), -1);
        }
        for (kind, index) in [(9, 0), (0, 99), (1, 99), (2, 99)] {
            assert_eq!(fw_get(m, kind, index), i32::MIN);
        }
        assert_eq!(fw_set(m, 0, 0, 0), 0);
        assert_eq!(fw_undo(m), 0);
        assert_eq!(fw_redo(m), 0);
        assert!(fw_export(m, 3).is_null());
        assert_eq!(bytes(fw_export(m, 0)), Character::default().encode());
        assert!(fw_blob_data(ptr::null()).is_null());
        assert_eq!(fw_blob_len(ptr::null()), 0);
        fw_blob_free(ptr::null_mut());
        fw_free(n);
        fw_free(m);
    }
}

#[test]
fn every_index_and_independent_blob_lifetime() {
    // SAFETY: model and blob are live, uniquely owned, and freed exactly once.
    unsafe {
        let model = fw_new();
        let mut expected = Editor::default();
        for (index, &morph) in Morph::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 0, index as u32, 350), 1);
            assert_eq!(fw_get(model, 0, index as u32), 350);
            expected.apply(Command::SetMorph(morph, 350)).unwrap();
        }
        for (index, &appearance) in Appearance::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 1, index as u32, 1), 1);
            assert_eq!(fw_get(model, 1, index as u32), 1);
            expected
                .apply(Command::SetAppearance(appearance, 1))
                .unwrap();
        }
        for (index, &joint) in Joint::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 2, index as u32, 100), 1);
            assert_eq!(fw_get(model, 2, index as u32), 100);
            expected.apply(Command::SetJoint(joint, 100)).unwrap();
        }
        let blob = fw_export(model, 0);
        assert_eq!(fw_blob_len(blob), formwright_engine::PROJECT_BYTES);
        assert_eq!(fw_set(model, 0, 0, -100), 1);
        fw_free(model);
        assert_eq!(bytes(blob), expected.character().encode());
    }
}
