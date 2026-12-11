// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall removes exactly the recorded group, or the recorded volume
//! before macOS was installed onto it, never anything by name: a decoy
//! NONOS - Data in the group of macOS survives, and a record naming the default
//! group, a group holding any other volume, or nothing at all, removes
//! nothing.

use super::fixture::*;
use super::flow_tests::{never_names_default, record, NONOS, REC};
use crate::flow::Stop;
use crate::flow_stage::uninstall;
use crate::guard::{Refusal, MIN_FREE};

const DECOY: [Vol; 1] = [("disk3s9", "NONOS - Data", &["Data"], Some(DEFAULT_GROUP), None)];

fn deletes(mac: &Recorded) -> Vec<String> {
    mac.ran.iter().filter(|c| c.contains("delete")).cloned().collect()
}

#[test]
fn the_recorded_group_is_removed_whole_and_the_decoy_stays() {
    let vols = [MACOS.as_slice(), &NONOS, &DECOY].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(deletes(&mac), [format!("diskutil apfs deleteVolumeGroup {NONOS_GROUP}")]);
    assert_eq!(mac.vols, [MACOS.as_slice(), &DECOY].concat());
    assert!(mac.files[REC].is_empty(), "the record is cleared");
    never_names_default(&mac);
}

#[test]
fn the_added_volume_alone_goes_before_macos_was_installed() {
    let vols =
        [MACOS.as_slice(), &[("disk3s7", "NONOS", &[] as &[&str], None, None)], &DECOY].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(deletes(&mac), [format!("diskutil apfs deleteVolume {}", uuid_of("disk3s7"))]);
    assert_eq!(mac.vols, [MACOS.as_slice(), &DECOY].concat());
}

#[test]
fn a_record_with_no_group_follows_the_volume_into_its_group() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(deletes(&mac), [format!("diskutil apfs deleteVolumeGroup {NONOS_GROUP}")]);
}

#[test]
fn nothing_is_removed_without_a_record_or_against_one_that_is_wrong() {
    let vols = [MACOS.as_slice(), &NONOS, &DECOY].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::NoRecord)));
    record(&mut mac, None, Some(DEFAULT_GROUP));
    assert_eq!(
        uninstall(&mut mac, REC),
        Err(Stop::Refused(Refusal::DefaultGroup(DEFAULT_GROUP.into())))
    );
    let mut odd = NONOS;
    odd[1].1 = "Projects";
    let mut mac2 = Recorded::new(&[MACOS.as_slice(), &odd].concat(), MIN_FREE, true);
    record(&mut mac2, None, Some(NONOS_GROUP));
    assert_eq!(uninstall(&mut mac2, REC), Err(Stop::Refused(Refusal::NotOurs("disk3s8".into()))));
    record(&mut mac2, None, Some("11111111-2222-4333-8444-555555555555"));
    assert_eq!(uninstall(&mut mac2, REC), Err(Stop::Refused(Refusal::NotThere)));
    for m in [&mac, &mac2] {
        assert!(deletes(m).is_empty());
    }
}
