// NONOS Operating System (AGPL-3.0-or-later)
//! What partition reads of the disks around the store of macOS: only partitions
//! on the disk of the store are ever taken for the ones it added.

use super::fixture::*;
use super::flow_tests::REC;
use crate::disks::{Partition, BOOT_TYPE};
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::record::parse;

const NOW: u64 = 1_796_472_000;

#[test]
fn a_nonos_partition_on_another_disk_is_never_taken_for_the_added_one() {
    let mut mac = Recorded::m5();
    mac.arrives_on_add = Some(Partition {
        device: "disk9s1".into(),
        size: 1 << 30,
        content: BOOT_TYPE.into(),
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
        content: BOOT_TYPE.into(),
        uuid: "11111111-2222-4333-8444-555555555555".into(),
    });
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Command("diskutil addPartition")));
    assert!(!mac.ran.iter().any(|c| c.contains("%183E2CB4")), "no data area after the stop");
}
