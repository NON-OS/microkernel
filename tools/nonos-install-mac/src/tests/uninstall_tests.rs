// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall removes exactly the recorded group, or the recorded volume
//! before macOS was installed onto it, never anything by name: a decoy
//! NONOS - Data in the group of macOS survives, and a record naming the default
//! group, a group holding any other volume, or nothing at all, removes
//! nothing.

use super::fixture::*;
use super::flow_tests::{never_names_default, record, NONOS, REC};
use crate::flow::Stop;
use crate::flow_uninstall::uninstall;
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

/// The owner is told, by the UUID of the removed group, that the picker stops
/// offering NONOS and where its boot policy stays; nothing names those of macOS.
#[test]
fn removing_the_group_says_what_becomes_of_the_picker_entry_and_policy() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    let said = mac.logged.join("\n");
    assert!(said.contains(&format!("{NONOS_GROUP} is gone")), "{said}");
    let folder = crate::boot_policy::policy_folder(NONOS_GROUP);
    assert!(said.contains(&format!("boot policy stays in {folder}")), "{said}");
    assert!(said.contains("bputil -d") && said.contains("Startup Disk"), "{said}");
    assert!(!said.contains(&format!("iSCPreboot/{DEFAULT_GROUP}")), "{said}");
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
    // No system was installed, so recoveryOS never made a policy for it.
    assert!(!mac.logged.iter().any(|l| l.contains("iSCPreboot")));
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
    // A group that is not there is gone, not wrong: nothing is deleted.
    record(&mut mac2, None, Some("11111111-2222-4333-8444-555555555555"));
    assert_eq!(uninstall(&mut mac2, REC), Ok(()));
    assert!(deletes(&mac2).is_empty(), "{:?}", deletes(&mac2));
    for m in [&mac, &mac2] {
        assert!(deletes(m).is_empty());
    }
}

/// A build without the partition feature has no code to erase partitions:
/// a record naming them stops uninstall before it removes anything, the
/// NONOS volumes included, and the record stays whole.
#[cfg(not(feature = "partition"))]
#[test]
fn a_build_without_partition_code_leaves_a_partition_record_whole() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    let store = "00000000-0000-4000-8000-000000000007";
    let r = crate::record::Record {
        group: Some(NONOS_GROUP.into()),
        store: Some(store.into()),
        ..Default::default()
    };
    mac.put_record(REC, crate::record::render(&r));
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::PartitionsNeedTheirBuild)));
    assert!(mac.ran.is_empty(), "{:?}", mac.ran);
    assert_eq!(crate::record::parse(&mac.files[REC]).unwrap(), r);
}

/// The NONOS group or the added volume, on record but already deleted: it
/// counts as removed, nothing is deleted, and the record is cleared.
#[test]
fn a_recorded_group_or_volume_already_gone_counts_as_removed() {
    for (volume, group) in [(Some("disk3s7"), Some(NONOS_GROUP)), (Some("disk3s7"), None)] {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &DECOY].concat(), MIN_FREE, true);
        record(&mut mac, volume, group);
        assert_eq!(uninstall(&mut mac, REC), Ok(()), "{volume:?} {group:?}");
        assert!(deletes(&mac).is_empty(), "{:?}", mac.ran);
        assert_eq!(mac.vols, [MACOS.as_slice(), &DECOY].concat());
        let r = crate::record::parse(&mac.files[REC]).unwrap();
        assert_eq!(r, crate::record::Record::default());
    }
}
