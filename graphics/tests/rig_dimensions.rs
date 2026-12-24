use formwright_engine::{Appearance, Command, Editor, Joint, Morph};
use formwright_geometry::rig_dimensions_mm;

#[test]
fn neutral_dimensions_and_shape_effects_are_anatomical_and_pose_independent() {
    let mut e = Editor::default();
    let before = e.character().encode();
    let neutral = rig_dimensions_mm(e.character());
    assert_eq!(neutral[0], 348); // shoulder-joint breadth
    assert_eq!(neutral[1], 172); // hip-joint breadth
    assert!((410..440).contains(&neutral[2])); // shoulder through elbow to wrist
    assert!((810..830).contains(&neutral[3])); // hip through knee to ankle
    assert_eq!(e.character().encode(), before);
    for (field, axis) in [
        (Morph::ShoulderWidth, 0),
        (Morph::HipWidth, 1),
        (Morph::ArmLength, 2),
        (Morph::LegLength, 3),
    ] {
        e.apply(Command::SetMorph(field, 1000)).unwrap();
        assert!(rig_dimensions_mm(e.character())[axis] > neutral[axis]);
        e.apply(Command::SetMorph(field, -1000)).unwrap();
        assert!(rig_dimensions_mm(e.character())[axis] < neutral[axis]);
        e.apply(Command::SetMorph(field, 0)).unwrap();
    }
    e.apply(Command::SetMorph(Morph::Height, 1000)).unwrap();
    let tall = rig_dimensions_mm(e.character());
    assert_eq!(&tall[..2], &neutral[..2]);
    assert!(tall[2] > neutral[2] && tall[3] > neutral[3]);
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 800))
        .unwrap();
    e.apply(Command::SetJoint(Joint::RightKneeBend, 700))
        .unwrap();
    e.apply(Command::SetAppearance(Appearance::Hair, 4))
        .unwrap();
    assert_eq!(rig_dimensions_mm(e.character()), tall);
}
