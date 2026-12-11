// NONOS Operating System (AGPL-3.0-or-later)
//! Uninstall half of `partition`, on the recorded M5 of the owner with
//! the renumbering of diskutil: each erase reads the disk again and finds its
//! partition by GPT UUID, never by a device name read before; the recorded
//! NONOS partitions must follow the store directly, nothing between, or
//! nothing is erased; and the size of the store afterwards is held against the
//! size recorded before the shrink.

use super::fixture::*;
use super::flow_tests::REC;
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::flow_uninstall::uninstall;
use crate::guard::Refusal;
use crate::record::{parse, Record};

/// 2026-12-05 12:00 UTC, as partition_tests.
const NOW: u64 = 1_796_472_000;
const GIB: u64 = 1 << 30;
const FOREIGN: &str = "F0F0F0F0-0000-4000-8000-000000000001";

fn erased(mac: &Recorded) -> Vec<String> {
    mac.ran.iter().filter(|c| c.contains("eraseVolume")).cloned().collect()
}

/// After the data area goes, another program puts a partition straight
/// after the store, so the boot area is now third after it and its old
/// slice names that partition. Uninstall reads the disk again, finds the
/// boot area no longer directly after the store, and erases nothing more:
/// least of the partition of all the other program by the stale name.
#[test]
fn a_disk_that_changes_between_erases_stops_before_the_next() {
    let mut mac = Recorded::m5();
    partition(&mut mac, 100 * GIB, REC, NOW).unwrap();
    let boot = parse(&mac.files[REC]).unwrap().boot.unwrap();
    mac.foreign_on_erase = Some("disk0s2".into());
    let r = uninstall(&mut mac, REC);
    assert_eq!(r, Err(Stop::Refused(Refusal::NotOurs("disk0s4".into()))));
    assert_eq!(erased(&mac), ["diskutil eraseVolume free free disk0s4"]);
    assert!(mac.parts.iter().any(|p| p.uuid == FOREIGN), "the other partition stays");
    assert!(mac.parts.iter().any(|p| p.uuid == boot), "the boot area stays, on record");
    assert!(!mac.ran.iter().any(|c| c.ends_with("resizeContainer disk0s2 0")));
    assert_eq!(parse(&mac.files[REC]).unwrap().boot, Some(boot));
}

/// A partition between the store and the recorded boot area, there before
/// uninstall starts, stops it before any erase: growing the store could not
/// take back the space of the boot area past it.
#[test]
fn nothing_is_erased_unless_the_areas_follow_the_store_directly() {
    let mut mac = Recorded::m5();
    partition(&mut mac, 0, REC, NOW).unwrap();
    mac.foreign_after("disk0s2");
    let r = uninstall(&mut mac, REC);
    assert_eq!(r, Err(Stop::Refused(Refusal::NotOurs("disk0s4".into()))));
    assert!(erased(&mac).is_empty());
    assert!(!mac.ran.iter().any(|c| c.ends_with(" 0")));
}

/// Grown back, the store is compared with its size before the shrink and
/// said; short of it, uninstall stops with the command that grows it, and
/// the record keeps the store.
#[test]
fn the_store_is_held_to_its_size_before_the_shrink() {
    let mut mac = Recorded::m5();
    let was = mac.parts.iter().find(|p| p.device == "disk0s2").unwrap().size;
    partition(&mut mac, 0, REC, NOW).unwrap();
    assert_eq!(parse(&mac.files[REC]).unwrap().store_size, Some(was));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    let said = format!("macOS's container is {was} bytes ({was} before NONOS)");
    assert!(mac.logged.contains(&said), "{:?}", mac.logged);
    assert_eq!(parse(&mac.files[REC]).unwrap(), Record::default());

    let mut short = Recorded::m5();
    partition(&mut short, 0, REC, NOW).unwrap();
    short.grow_short = GIB;
    let r = uninstall(&mut short, REC);
    assert_eq!(r, Err(Stop::Command("growing macOS's container back to its size")));
    let said = format!(
        "macOS's container is {} bytes, {was} before NONOS: grow it with \
         `sudo diskutil apfs resizeContainer disk0s2 0`",
        was - GIB
    );
    assert!(short.logged.contains(&said), "{:?}", short.logged);
    assert!(parse(&short.files[REC]).unwrap().store.is_some());
}

/// The NONOS group on record but already deleted: uninstall still erases
/// the recorded partitions and grows macOS back.
#[test]
fn a_group_already_gone_still_gives_macos_its_space_back() {
    let mut mac = Recorded::m5();
    let before = mac.parts.clone();
    partition(&mut mac, 0, REC, NOW).unwrap();
    let mut r = parse(&mac.files[REC]).unwrap();
    r.group = Some("11111111-2222-4333-8444-555555555555".into());
    mac.put_record(REC, crate::record::render(&r));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.parts, before);
    assert_eq!(parse(&mac.files[REC]).unwrap(), Record::default());
}

/// Boot and data lines with no store on record are cleared, nothing is
/// erased, and an area still on the disk is named with its erase command.
#[test]
fn areas_on_record_with_no_store_are_cleared_and_named() {
    let mut mac = Recorded::m5();
    partition(&mut mac, 0, REC, NOW).unwrap();
    let mut r = parse(&mac.files[REC]).unwrap();
    (r.store, r.store_size, r.volume) = (None, None, Some(uuid_of("disk3s9")));
    mac.put_record(REC, crate::record::render(&r));
    let before = mac.parts.clone();
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(parse(&mac.files[REC]).unwrap(), Record::default());
    assert_eq!(mac.parts, before);
    assert!(erased(&mac).is_empty());
    let said = "`sudo diskutil eraseVolume free free disk0s3`";
    assert!(mac.logged.iter().any(|l| l.contains(said)), "{:?}", mac.logged);
}
