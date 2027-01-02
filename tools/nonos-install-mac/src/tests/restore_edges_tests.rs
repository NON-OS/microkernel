// NONOS Operating System (AGPL-3.0-or-later)
//! The container of macOS at the stops of `partition` and `uninstall`: a
//! shrink that failed and still changed macOS, a growing back that failed,
//! and an area on the disk that the record knows by another UUID.

use super::fixture::*;
use super::flow_tests::REC;
use super::hooked::Hooked;
use crate::area::Area;
use crate::flow::Stop;
use crate::flow_areas::settle;
use crate::flow_partition::partition;
use crate::flow_uninstall::uninstall;
use crate::guard::Refusal;
use crate::mac::Ran;
use crate::record::{parse, render, Record};

const NOW: u64 = 1_796_472_000;
const OTHER: &str = "11111111-2222-4333-8444-555555555555";

#[test]
fn a_shrink_that_failed_and_changed_macos_says_so() {
    let mut mac = Recorded::m5();
    let at = |m: &mut Recorded, c: &str| {
        let shrinks = c.contains("resizeContainer");
        if shrinks {
            let root = crate::apfs::info(M5_ROOT).unwrap().device;
            let v = m.vols.iter_mut().find(|v| root.starts_with(v.0) && v.2.contains(&"System"));
            v.unwrap().1 = "Another name";
        }
        shrinks.then(|| Ran { ok: false, out: Vec::new() })
    };
    let r = partition(&mut Hooked { mac: &mut mac, at }, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::DefaultChanged)));
}

#[test]
fn a_store_that_does_not_grow_back_stops_uninstall_with_or_without_a_size() {
    for sized in [true, false] {
        let mut mac = Recorded::m5();
        partition(&mut mac, REC, NOW).unwrap();
        let mut r = parse(&mac.files[REC]).unwrap();
        r.store_size = r.store_size.filter(|_| sized);
        mac.put_record(REC, render(&r));
        mac.resize_fails = true;
        let stop = Err(Stop::Command("diskutil apfs resizeContainer"));
        assert_eq!(uninstall(&mut mac, REC), stop);
        assert!(parse(&mac.files[REC]).unwrap().store.is_some(), "the store stays on record");
    }
}

#[test]
fn an_area_on_record_under_another_uuid_is_left_to_the_person() {
    let mut mac = Recorded::m5();
    partition(&mut mac, REC, NOW).unwrap();
    let store = mac.parts.iter().find(|p| p.device == "disk0s2").unwrap().clone();
    let mut r = Record { store: Some(store.uuid.clone()), ..Default::default() };
    *r.area_mut(Area::Boot) = Some(OTHER.into());
    let kept = r.clone();
    mac.logged.clear();
    settle(&mut mac, &store, REC, &mut r);
    assert_eq!(r, kept);
    assert!(mac.logged[0].contains("restore it by hand"), "{:?}", mac.logged);
}
