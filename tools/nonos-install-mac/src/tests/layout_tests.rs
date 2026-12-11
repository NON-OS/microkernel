// NONOS Operating System (AGPL-3.0-or-later)
//! Apple layout and nothing else: the disk of the M5 as recorded passes, and
//! each way a disk can differ from it is refused before anything changes.

use super::fixture::*;
use super::flow_tests::REC;
use crate::apfs::containers;
use crate::disks::{partitions, Partition};
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::guard::Refusal;
use crate::layout::not_apple;

const NOW: u64 = 1_796_472_000;
const M5_DISKS: &[u8] = include_bytes!("fixtures/m5/disk-list.plist");

fn m5() -> (crate::apfs::Container, Partition, Vec<Partition>) {
    let c = containers(M5_APFS_LIST).unwrap().into_iter().find(|c| c.reference == "disk3").unwrap();
    let parts = partitions(M5_DISKS).unwrap();
    let store = parts.iter().find(|p| p.device == "disk0s2").unwrap().clone();
    (c, store, parts)
}

#[test]
fn the_recorded_m5_is_apples_layout() {
    let (c, store, parts) = m5();
    assert_eq!(not_apple(&c, &store, &parts), None);
}

#[test]
fn a_container_on_two_stores_or_short_of_its_store_is_refused() {
    let (mut c, store, parts) = m5();
    c.stores = 2;
    assert!(not_apple(&c, &store, &parts).is_some());
    let (mut c, store, parts) = m5();
    c.ceiling -= 1 << 20;
    assert!(not_apple(&c, &store, &parts).is_some());
}

#[test]
fn another_partition_a_missing_one_or_another_order_is_refused() {
    let (c, store, parts) = m5();
    let extra = Partition {
        device: "disk0s4".into(),
        size: 2 << 30,
        content: "Apple_APFS".into(),
        uuid: "AAAAAAAA-0000-4000-8000-000000000001".into(),
    };
    let with = [parts.clone(), vec![extra]].concat();
    assert!(not_apple(&c, &store, &with).is_some(), "a partition after Recovery");
    let without: Vec<Partition> = parts.iter().filter(|p| p.device != "disk0s3").cloned().collect();
    assert!(not_apple(&c, &store, &without).is_some(), "no Recovery");
    let mut swapped = parts.clone();
    swapped.swap(0, 1);
    assert!(not_apple(&c, &store, &swapped).is_some(), "the store first");
}

#[test]
fn partition_beside_another_os_changes_nothing() {
    let mut mac = Recorded::m5();
    let at = mac.parts.iter().position(|p| p.device == "disk0s2").unwrap();
    mac.parts.insert(
        at + 1,
        Partition {
            device: "disk0s3".into(),
            size: 2 << 30,
            content: "Apple_APFS".into(),
            uuid: "AAAAAAAA-0000-4000-8000-000000000002".into(),
        },
    );
    mac.renumber("disk0");
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::NotAppleLayout("disk0".into()))));
    assert!(!mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition")));
    assert!(!mac.files.contains_key(REC));
}
