// NONOS Operating System (AGPL-3.0-or-later)
//! A `partition` run cut off between adding an area and recording it, by a
//! kill or a power cut: uninstall still finds the area by its place
//! directly after the recorded store, erases it, and grows macOS back.

use super::fixture::*;
use super::flow_tests::REC;
use crate::area::{Area, AREAS, OLD_DATA_TYPE};
use crate::disks::Partition;
use crate::flow_partition::partition;
use crate::flow_prepare::prepare;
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

/// `r` with the first `kept` areas on record and no more.
fn only(kept: usize, mut r: Record) -> Record {
    AREAS.into_iter().skip(kept).for_each(|a| *r.area_mut(a) = None);
    r
}

fn nonos_left(mac: &Recorded) -> Vec<&Partition> {
    mac.parts.iter().filter(|p| Area::of(&p.content).is_some()).collect()
}

#[test]
fn areas_added_but_never_recorded_are_found_after_the_store_and_removed() {
    for kept in 0..AREAS.len() {
        let (mut mac, full) = cut_off(|r| only(kept, r));
        let size = full.store_size.unwrap();
        assert_eq!(uninstall(&mut mac, REC), Ok(()));
        assert!(nonos_left(&mac).is_empty(), "every area erased");
        let store = mac.parts.iter().find(|p| Some(&p.uuid) == full.store.as_ref()).unwrap();
        assert_eq!(store.size, size, "macOS back to its size");
    }
}

#[test]
fn a_nonos_type_partition_anywhere_but_after_the_store_is_never_taken() {
    let (mut mac, _) = cut_off(|r| only(0, r));
    // The areas are gone by hand and one of the type sits after Recovery.
    mac.parts.retain(|p| Area::of(&p.content).is_none());
    mac.parts.push(Partition {
        device: "disk0s9".into(),
        size: 1 << 30,
        content: Area::Boot.kind().into(),
        uuid: "B0B0B0B0-0000-4000-8000-000000000001".into(),
    });
    mac.renumber("disk0");
    let _ = uninstall(&mut mac, REC);
    assert!(!mac.ran.iter().any(|c| c.contains("eraseVolume")), "{:?}", mac.ran);
    assert_eq!(nonos_left(&mac).len(), 1);
}

/// The disk as an earlier build left it: the boot area, then one data area
/// of the old type, both on record or the second cut off before it was.
#[test]
fn the_one_data_area_of_an_earlier_build_is_still_removed() {
    for recorded in [true, false] {
        let (mut mac, full) = cut_off(|r| only(1, r));
        let [store, plan, data] = [Area::Store, Area::Plan, Area::Data].map(Area::kind);
        mac.parts.retain(|p| p.content != store && p.content != plan);
        let old = mac.parts.iter_mut().find(|p| p.content == data).unwrap();
        old.content = OLD_DATA_TYPE.into();
        let data = recorded.then(|| old.uuid.clone());
        mac.renumber("disk0");
        mac.put_record(REC, render(&Record { data, ..only(1, full) }));
        assert_eq!(uninstall(&mut mac, REC), Ok(()), "recorded {recorded}");
        assert!(nonos_left(&mac).is_empty(), "recorded {recorded}");
    }
}

/// An area out of its order is not one the stopped run added there.
#[test]
fn an_area_out_of_order_after_the_store_is_never_taken() {
    let (mut mac, _) = cut_off(|r| only(1, r));
    mac.parts.retain(|p| p.content != Area::Store.kind());
    mac.renumber("disk0");
    let _ = uninstall(&mut mac, REC);
    assert_eq!(nonos_left(&mac).len(), 2, "{:?}", mac.ran);
}

/// The record is two files, so a kill can fall between them, with the copy
/// of root a line ahead. Wherever a run is killed, uninstall goes on by
/// that copy and macOS has its whole disk back.
#[test]
fn a_run_killed_at_any_step_is_undone_by_uninstall() {
    for step in 0.. {
        let mut mac = Recorded::m5();
        let before = (mac.parts.clone(), mac.vols.clone());
        prepare(&mut mac, false, REC).unwrap();
        (mac.steps, mac.dies_at) = (0, Some(step));
        let run = std::panic::AssertUnwindSafe(|| partition(&mut mac, REC, NOW));
        if let Ok(whole) = std::panic::catch_unwind(run) {
            assert_eq!(whole, Ok(()));
            assert!(step > 30, "every step was killed at: {step}");
            break;
        }
        mac.dies_at = None;
        assert_eq!(uninstall(&mut mac, REC), Ok(()), "killed at step {step}");
        assert_eq!((mac.parts, mac.vols), before, "killed at step {step}");
    }
}
