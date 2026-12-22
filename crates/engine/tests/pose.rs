use formwright_engine::{Character, Command, Editor, Error, Joint};

#[test]
fn pose_commands_roundtrip_and_neutral_keeps_the_exact_v1_contract() {
    let old = Character::default().encode();
    assert_eq!(old.len(), 44);
    assert_eq!(&old[..8], b"FWRIGHT1");
    let mut editor = Editor::new(Character::decode(&old).unwrap());
    for (i, joint) in Joint::ALL.into_iter().take(5).enumerate() {
        let (lo, hi) = joint.range();
        let value = if i % 2 == 0 { hi } else { lo };
        editor.apply(Command::SetJoint(joint, value)).unwrap();
        assert_eq!(editor.character().joint(joint), value);
    }
    let bytes = editor.character().encode();
    assert_eq!(&bytes[..8], b"FWRIGHT2");
    assert_eq!(bytes.len(), 54);
    assert_eq!(Character::decode(&bytes), Ok(editor.character().clone()));
    assert_ne!(
        editor.character().fingerprint(),
        Character::default().fingerprint()
    );
    for joint in Joint::ALL {
        editor.apply(Command::SetJoint(joint, 0)).unwrap();
    }
    assert_eq!(editor.character().encode(), old);
    assert!(editor.undo());
    assert_ne!(editor.character().encode(), old);
    assert!(editor.redo());
    assert_eq!(editor.character().encode(), old);
}
#[test]
fn pose_limits_are_atomic_and_malformed_v2_is_rejected() {
    let mut editor = Editor::default();
    for joint in Joint::ALL {
        let (lo, hi) = joint.range();
        assert_eq!(
            editor.apply(Command::SetJoint(joint, lo - 1)),
            Err(Error::OutOfRange)
        );
        assert_eq!(
            editor.apply(Command::SetJoint(joint, hi + 1)),
            Err(Error::OutOfRange)
        );
        assert_eq!(editor.character().joint(joint), 0);
    }
    let joint = Joint::ALL[0];
    editor
        .apply(Command::SetJoint(joint, joint.range().1))
        .unwrap();
    let bytes = editor.character().encode();
    for i in 0..bytes.len() {
        assert!(Character::decode(&bytes[..i]).is_err());
        let mut bad = bytes.clone();
        bad[i] ^= 1;
        assert!(Character::decode(&bad).is_err());
    }
}
#[test]
fn valid_checksum_rejects_out_of_range_pose_and_noncanonical_neutral_v2() {
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::HeadYaw, 100)).unwrap();
    let bytes = e.character().encode();
    let fix = |v: &mut Vec<u8>| {
        let end = v.len() - 8;
        let h = v[..end].iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        v[end..].copy_from_slice(&h.to_le_bytes());
    };
    let mut zero = bytes.clone();
    zero[36..38].fill(0);
    fix(&mut zero);
    assert_eq!(Character::decode(&zero), Err(Error::InvalidFile));
    let mut bad = bytes;
    bad[36..38].copy_from_slice(&451i16.to_le_bytes());
    fix(&mut bad);
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
}

#[test]
fn lower_body_pose_uses_v3_and_downgrades_to_exact_v2() {
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::HeadYaw, 150)).unwrap();
    let v2 = e.character().encode();
    assert_eq!(&v2[..8], b"FWRIGHT2");
    assert_eq!(v2.len(), 54);
    for joint in Joint::ALL.into_iter().skip(5).take(5) {
        e.apply(Command::SetJoint(joint, joint.range().1)).unwrap();
    }
    let v3 = e.character().encode();
    assert_eq!(&v3[..8], b"FWRIGHT3");
    assert_eq!(v3.len(), 64);
    let mut bad = v3.clone();
    bad[7] = b'9';
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
    assert_eq!(Character::decode(&v3), Ok(e.character().clone()));
    for joint in Joint::ALL.into_iter().skip(5).take(5) {
        e.apply(Command::SetJoint(joint, 0)).unwrap();
    }
    assert_eq!(e.character().encode(), v2);
}

#[test]
fn distal_pose_v4_roundtrip_preserves_older_canonical_snapshots() {
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftKneeBend, 450))
        .unwrap();
    let v3 = e.character().encode();
    assert_eq!(v3.len(), 64);
    for j in Joint::ALL.into_iter().skip(10).take(5) {
        e.apply(Command::SetJoint(j, j.range().1)).unwrap();
    }
    let v4 = e.character().encode();
    assert_eq!(&v4[..8], b"FWRIGHT4");
    assert_eq!(v4.len(), 74);
    assert_eq!(Character::decode(&v4), Ok(e.character().clone()));
    let mut bad = v4;
    bad[7] = b'9';
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
    for j in Joint::ALL.into_iter().skip(10).take(5) {
        e.apply(Command::SetJoint(j, 0)).unwrap();
    }
    assert_eq!(e.character().encode(), v3);
}

#[test]
fn finger_pose_is_canonical_and_old_distal_bytes_are_retained() {
    use formwright_engine::{Character, Command, Editor, Joint};
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftWristFlex, 300))
        .unwrap();
    let old = e.character().encode();
    assert_eq!(old.len(), 74);
    e.apply(Command::SetJoint(Joint::LeftFingerCurl, 650))
        .unwrap();
    let new = e.character().encode();
    assert_eq!(&new[..8], b"FWRIGHT5");
    assert_eq!(new.len(), 82);
    let mut corrupt = new.clone();
    corrupt[7] = b'9';
    assert!(Character::decode(&corrupt).is_err());
    assert_eq!(Character::decode(&new).unwrap(), *e.character());
    assert!(
        e.apply(Command::SetJoint(Joint::LeftThumbCurl, 901))
            .is_err()
    );
    e.apply(Command::SetJoint(Joint::LeftFingerCurl, 0))
        .unwrap();
    assert_eq!(e.character().encode(), old);
    assert_eq!(Character::decode(&old).unwrap(), *e.character());
}
