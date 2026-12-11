// NONOS Operating System (AGPL-3.0-or-later)
//! A `partition` run cut off between adding an area and recording it, by a
//! kill or a power cut: uninstall still finds the area by its place
//! directly after the recorded store, erases it, and grows macOS back.

use super::fixture::*;
use super::flow_tests::REC;
use crate::disks::{Partition, BOOT_TYPE, DATA_TYPE};
use crate::flow_partition::partition;
use crate::flow_uninstall::uninstall;
use crate::record::{parse, render, Record};

const NOW: u64 = 1_796_472_000;

/// The M5 after a whole `partition`, its record cut back to `keep`.
fn cut_off(keep: impl Fn(Record) -> Record) -> (Recorded, Record) {
    let mut mac = Recorded::m5();
    partition(&mut mac, REC, NOW).unwrap();
    let full = parse(&mac.files[REC]).unwrap();
    mac.put_record(REC, render(&keep(full.clone())));
    (mac, full)
}

fn nonos_left(mac: &Recorded) -> Vec<&Partition> {
    let ours = |p: &&Partition| p.content == BOOT_TYPE || p.content == DATA_TYPE;
    mac.parts.iter().filter(ours).collect()
}

#[test]
fn areas_added_but_never_recorded_are_found_after_the_store_and_removed() {
    let cuts: [fn(Record) -> Record; 2] =
        [|r| Record { boot: None, data: None, ..r }, |r| Record { data: None, ..r }];
    for cut in cuts {
        let (mut mac, full) = cut_off(cut);
        let size = full.store_size.unwrap();
        assert_eq!(uninstall(&mut mac, REC), Ok(()));
        assert!(nonos_left(&mac).is_empty(), "both areas erased");
        let store = mac.parts.iter().find(|p| Some(&p.uuid) == full.store.as_ref()).unwrap();
        assert_eq!(store.size, size, "macOS back to its size");
    }
}

#[test]
fn a_nonos_type_partition_anywhere_but_after_the_store_is_never_taken() {
    let (mut mac, _) = cut_off(|r| Record { boot: None, data: None, ..r });
    // The areas are gone by hand and one of the type sits after Recovery.
    mac.parts.retain(|p| p.content != BOOT_TYPE && p.content != DATA_TYPE);
    mac.parts.push(Partition {
        device: "disk0s9".into(),
        size: 1 << 30,
        content: BOOT_TYPE.into(),
        uuid: "B0B0B0B0-0000-4000-8000-000000000001".into(),
    });
    mac.renumber("disk0");
    let _ = uninstall(&mut mac, REC);
    assert!(!mac.ran.iter().any(|c| c.contains("eraseVolume")), "{:?}", mac.ran);
    assert_eq!(nonos_left(&mac).len(), 1);
}
