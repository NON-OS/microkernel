// NONOS Operating System (AGPL-3.0-or-later)
//! A recorded group diskutil no longer lists, while the volume the
//! installer added is still there: it is not gone, so the record stays
//! until that volume is removed, and it is removed only while it is as
//! `prepare` made it.

use super::fixture::*;
use super::flow_tests::{record, REC};
use crate::flow::Stop;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};

const OTHER_GROUP: &str = "11111111-2222-4333-8444-555555555555";

/// The Mac with `left` the one NONOS volume, the volume and its group on
/// record, and how its uninstall ends.
fn uninstalled(left: Vol) -> (Recorded, Result<(), Stop>) {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &[left]].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
    let r = uninstall(&mut mac, REC);
    (mac, r)
}

#[test]
fn a_volume_still_there_without_its_group_keeps_the_record() {
    for left in [
        ("disk3s7", "NONOS", &["System"] as &[&str], None, None),
        ("disk3s7", "NONOS - Data", &["Data"], None, None),
        ("disk3s7", "Projects", &[], None, None),
        ("disk3s7", "NONOS", &[], Some(OTHER_GROUP), None),
        ("disk3s7", "NONOS", &[], Some(DEFAULT_GROUP), None),
    ] {
        let (mac, r) = uninstalled(left);
        assert_eq!(r, Err(Stop::Refused(Refusal::NotOurs("disk3s7".into()))), "{left:?}");
        assert!(!mac.ran.iter().any(|c| c.contains("delete")), "{left:?}");
        assert!(mac.written.is_empty() && !mac.files[REC].is_empty(), "{left:?}");
    }
}

#[test]
fn the_added_volume_left_bare_is_removed_by_its_uuid() {
    let (mac, r) = uninstalled(("disk3s7", "NONOS", &[], None, None));
    assert_eq!(r, Ok(()));
    let delete = format!("diskutil apfs deleteVolume {}", uuid_of("disk3s7"));
    assert!(mac.ran.contains(&delete), "{:?}", mac.ran);
    assert_eq!(mac.vols, MACOS.to_vec());
    assert!(mac.files[REC].is_empty());
}
