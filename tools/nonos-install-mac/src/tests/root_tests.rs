// NONOS Operating System (AGPL-3.0-or-later)
//! The running system on macOS 11 and later, whose root is the System
//! volume sealed snapshot, and a Mac with a second, external container:
//! the default group is taken from the volume of the snapshot, and the
//! NONOS volume goes only into the container macOS runs from.

use super::fixture::*;
use super::flow_tests::REC;
use crate::flow::{running, snapshot_parent, Stop};
use crate::flow_prepare::prepare;
use crate::flow_uninstall::uninstall;
use crate::guard::MIN_FREE;

const OTHER_GROUP: &str = "77777777-6666-4555-8444-333333333333";
const EXTERNAL: [Vol; 2] = [
    ("disk5s1", "Backup", &["Data"], Some(OTHER_GROUP), Some("/Volumes/Backup")),
    ("disk5s2", "Backup", &["System"], Some(OTHER_GROUP), None),
];

#[test]
fn a_snapshot_device_names_its_volume() {
    assert_eq!(snapshot_parent("disk3s3s1").as_deref(), Some("disk3s3"));
    assert_eq!(snapshot_parent("disk12s5s2").as_deref(), Some("disk12s5"));
    for not in ["disk3s3", "disk3", "disk3s3s", "disk3sXs1", "disk3s3s1s1", "dev3s3s1", ""] {
        assert_eq!(snapshot_parent(not), None, "{not}");
    }
}

#[test]
fn the_default_group_is_the_snapshot_volumes() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    let sys = running(&mut mac).unwrap();
    assert_eq!((sys.device.as_str(), sys.group.as_deref()), ("disk3s1", Some(DEFAULT_GROUP)));
    assert_eq!(mac.ran, ["diskutil info -plist /", "diskutil info -plist disk3s1"]);
}

#[test]
fn a_root_whose_volume_has_no_group_is_refused() {
    let no_group: [Vol; 1] = [("disk3s1", "Macintosh HD", &["System"], None, Some("/"))];
    let mut mac = Recorded::new(&no_group, MIN_FREE, true);
    assert_eq!(running(&mut mac), Err(Stop::Unreadable("the running system's group")));
}

#[test]
fn the_volume_goes_into_macos_container_and_the_external_one_is_left_alone() {
    let vols = [MACOS.as_slice(), &EXTERNAL].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    assert_eq!(prepare(&mut mac, false, REC), Ok(()));
    let adds: Vec<_> = mac.ran.iter().filter(|c| c.contains("addVolume")).collect();
    assert_eq!(adds, ["diskutil apfs addVolume disk3 APFS NONOS"]);
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.vols, vols, "macOS and the external disk as they were");
    assert!(!mac.ran.iter().any(|c| c.contains("disk5") && !c.starts_with("diskutil info")));
}
