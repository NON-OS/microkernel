// NONOS Operating System (AGPL-3.0-or-later)
//! What partition reads of the disks around the store of macOS before and after
//! it changes them: macOS on the internal storage, no volume of its
//! container locked or mid-encryption, and only partitions on the store
//! own disk taken for the ones it added.

use super::fixture::*;
use super::flow_tests::REC;
use crate::area::Area;
use crate::disks::Partition;
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::guard::Refusal;
use crate::record::parse;

fn changed_nothing(mac: &Recorded) -> bool {
    !mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition"))
        && !mac.files.contains_key(REC)
}

#[test]
fn a_locked_volume_or_filevault_turning_on_or_off_stops_before_any_change() {
    for (dev, key) in [("disk3s5", "CryptoMigrationOn"), ("disk3s8", "Locked")] {
        let mut mac = Recorded::m5();
        mac.volume_flag = Some((dev, key));
        let r = partition(&mut mac, REC, NOW);
        assert_eq!(r, Err(Stop::Refused(Refusal::Encrypting(dev.into()))), "{key}");
        assert!(changed_nothing(&mac), "{key}");
    }
    // FileVault on and finished, as on the recorded M5, is no reason to stop.
    assert_eq!(partition(&mut Recorded::m5(), REC, NOW), Ok(()));
}

#[test]
fn macos_on_an_external_or_removable_disk_stops_before_any_change() {
    for (key, to) in [("RemovableMediaOrExternalDevice", true), ("Internal", false)] {
        let mut mac = Recorded::m5();
        mac.root = Some(set_in(M5_ROOT, "DeviceIdentifier", "disk3s1s1", key, to));
        let r = partition(&mut mac, REC, NOW);
        assert_eq!(r, Err(Stop::Refused(Refusal::NotInternal("disk3s1s1".into()))), "{key}");
        assert!(changed_nothing(&mac), "{key}");
    }
}

const NOW: u64 = 1_796_472_000;

#[test]
fn a_nonos_partition_on_another_disk_is_never_taken_for_the_added_one() {
    let mut mac = Recorded::m5();
    mac.arrives_on_add = Some(Partition {
        device: "disk9s1".into(),
        size: 1 << 30,
        content: Area::Boot.kind().into(),
        uuid: "11111111-2222-4333-8444-555555555555".into(),
    });
    assert_eq!(partition(&mut mac, REC, NOW), Ok(()));
    let r = parse(&mac.files[REC]).unwrap();
    let boot = mac.parts.iter().find(|p| p.device == "disk0s3").unwrap();
    assert_eq!(r.boot.as_deref(), Some(boot.uuid.as_str()));
    assert_ne!(r.boot.as_deref(), Some("11111111-2222-4333-8444-555555555555"));
}

#[test]
fn two_new_partitions_of_the_type_on_the_disk_stop_the_run() {
    let mut mac = Recorded::m5();
    mac.arrives_on_add = Some(Partition {
        device: "disk0s9".into(),
        size: 1 << 30,
        content: Area::Boot.kind().into(),
        uuid: "11111111-2222-4333-8444-555555555555".into(),
    });
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Command("diskutil addPartition")));
    assert_eq!(mac.ran.iter().filter(|c| c.contains("addPartition")).count(), 1);
}
