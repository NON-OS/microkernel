// NONOS Operating System (AGPL-3.0-or-later)
//! The NONOS partitions on the M5 of the owner: the container shrunk of macOS only by
//! resizeContainer and only with a backup from today or yesterday and 60 GB
//! left free; the four areas added after it and
//! recorded by GPT UUID; every volume, the decoy and the user volume among
//! them, as it was; a resize diskutil refuses changes nothing; uninstall
//! erases exactly the recorded partitions, each still of the type of NONOS, and
//! grows macOS back to its full size.

use super::fixture::*;
use super::flow_tests::REC;
use crate::area::{Area, AREAS};
use crate::disks::{fresh_backup, local_seconds, plan, Partition, ALIGN};
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};
use crate::record::{parse, render, Record};

/// 2026-12-05 12:00 UTC; the backup of the fixture is that of 2026-12-04.
const NOW: u64 = 1_796_472_000;
const GIB: u64 = 1 << 30;
/// The four areas, and a MiB to spare for each.
const TAKE: u64 = (4 + 1 + 128) * GIB + (8 << 20) + 4 * ALIGN;

fn store(mac: &Recorded) -> Partition {
    mac.parts.iter().find(|p| p.device == "disk0s2").unwrap().clone()
}

#[test]
fn a_backup_counts_from_today_or_yesterday_only() {
    assert!(fresh_backup("/Volumes/TM/2026-12-05-090000.backup", NOW));
    assert!(fresh_backup("/Volumes/TM/2026-12-04-120000\n", NOW));
    assert!(!fresh_backup("/Volumes/TM/2026-12-03-235959", NOW));
    assert!(!fresh_backup("/Volumes/TM/2026-12-06-000000", NOW), "a date to come");
    for bad in [
        "",
        "/Volumes/TM/latest",
        "/x/2026-13-01-000000",
        "/x/2026-12-05-0900",
        "/x/2026-12-05",
        "/x/2026-12-05-abcdef",
        "/x/2026-12-05-09000 ",
    ] {
        assert!(!fresh_backup(bad, NOW), "{bad}");
    }
}

/// A backup still running is no backup; and the stamp is local time, so
/// "today" is that of the Mac: at 20:00 UTC it is already tomorrow at UTC+9,
/// where a backup from 23:00 local two evenings back is stale; and at
/// 02:00 UTC it is still the day before at UTC-10, where a backup two UTC
/// days back is that of yesterday.
#[test]
fn a_backup_is_complete_and_dated_in_the_macs_own_time_zone() {
    assert!(!fresh_backup("/Volumes/TM/2026-12-05-090000.inprogress", NOW));
    assert!(!fresh_backup("/Volumes/TM/2026-12-05-090000.backup.inprogress", NOW));
    let evening = NOW + 8 * 3600;
    let tokyo = local_seconds(evening, 9 * 3600);
    assert!(fresh_backup("/x/2026-12-04-230000", evening), "UTC: yesterday");
    assert!(!fresh_backup("/x/2026-12-04-230000", tokyo), "UTC+9: two days back");
    assert!(fresh_backup("/x/2026-12-05-230000", tokyo));
    let night = NOW + 14 * 3600;
    let honolulu = local_seconds(night, -10 * 3600);
    assert!(!fresh_backup("/x/2026-12-04-090000", night), "UTC: two days back");
    assert!(fresh_backup("/x/2026-12-04-090000", honolulu), "UTC-10: yesterday");
    assert!(!fresh_backup("/x/2026-12-06-010000", honolulu), "a date to come there");
}

#[test]
fn the_plan_takes_the_four_areas_and_keeps_60_gb() {
    let mac = Recorded::m5();
    let s = store(&mac);
    let new = plan(&s, mac.free, MIN_FREE).unwrap();
    assert_eq!(new, (s.size - TAKE) & !(ALIGN - 1));
    assert_eq!(new % ALIGN, 0);
    assert!(s.size - new >= TAKE);
    assert!(plan(&s, s.size + 1, MIN_FREE).is_none(), "more free than the store holds");
    let need = TAKE + MIN_FREE;
    assert!(plan(&s, need, MIN_FREE).is_some());
    assert!(plan(&s, need - 1, MIN_FREE).is_none(), "under 60 GB left");
    // A store diskutil reports smaller than its own free space is refused,
    // never wrapped round to a size near 2^64.
    let small = Partition { size: 4 * GIB, ..s.clone() };
    assert!(plan(&small, mac.free, MIN_FREE).is_none());
}

fn added(after: &str, area: Area, size: u64) -> String {
    format!("diskutil addPartition {after} %{}% %noformat% {size}B", area.kind())
}

#[test]
fn partition_shrinks_macos_adds_and_records_the_areas_and_touches_no_volume() {
    let mut mac = Recorded::m5();
    let (vols, before) = (mac.vols.clone(), mac.parts.clone());
    assert_eq!(partition(&mut mac, REC, NOW), Ok(()));
    let changes: Vec<&String> =
        mac.ran.iter().filter(|c| c.starts_with("diskutil") && !c.contains("-plist")).collect();
    let new = (store(&Recorded::m5()).size - TAKE) & !(ALIGN - 1);
    assert_eq!(
        changes,
        [
            &format!("diskutil apfs resizeContainer disk0s2 {new}B"),
            // diskutil numbers slices in on-disk order: the boot area,
            // right after the store, is disk0s3, and Recovery moves on.
            &added("disk0s2", Area::Boot, 4 * GIB),
            &added("disk0s3", Area::Store, GIB),
            &added("disk0s4", Area::Plan, 8 << 20),
            &added("disk0s5", Area::Data, 128 * GIB),
        ]
    );
    let r = parse(&mac.files[REC]).unwrap();
    assert_eq!(r.store.as_deref(), Some(before[1].uuid.as_str()));
    let ours: Vec<&str> = mac.parts.iter().map(|p| p.content.as_str()).collect();
    assert_eq!(
        ours[..7],
        [&["Apple_APFS_ISC", "Apple_APFS"], &AREAS.map(Area::kind)[..], &["Apple_APFS_Recovery"]]
            .concat()
    );
    for (i, a) in AREAS.into_iter().enumerate() {
        assert_eq!(r.area(a).as_deref(), Some(mac.parts[2 + i].uuid.as_str()), "{a:?}");
    }
    assert_eq!(mac.vols, vols, "every volume, the decoy and the user volume among them, as it was");
}

#[test]
fn no_fresh_backup_too_little_room_or_a_second_run_changes_nothing() {
    let mut stale = Recorded::m5();
    let r = partition(&mut stale, REC, NOW + 2 * 86_400);
    assert_eq!(r, Err(Stop::Refused(Refusal::NoBackup)));
    let mut full = Recorded::m5();
    full.free = TAKE + MIN_FREE - 1;
    let r = partition(&mut full, REC, NOW);
    assert!(matches!(r, Err(Stop::Refused(Refusal::TooLittleFree { .. }))));
    let mut twice = Recorded::m5();
    partition(&mut twice, REC, NOW).unwrap();
    let r = partition(&mut twice, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::ShrunkAlready(store(&twice).uuid))));
    for m in [&stale, &full] {
        assert!(!m.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition")));
    }
    assert_eq!(twice.ran.iter().filter(|c| c.contains("resizeContainer")).count(), 1);
}

/// A record holding only the size of the store, as a run left it before the
/// store itself was recorded with it, refuses a second shrink too.
#[test]
fn a_size_alone_on_record_stops_a_second_shrink() {
    let mut mac = Recorded::m5();
    let r = Record { store_size: Some(store(&mac).size), ..Default::default() };
    mac.put_record(REC, render(&r));
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::ShrunkAlready("unrecorded".into()))));
    assert!(!mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition")));
}

/// A resizeContainer that stops partway leaves the store on record, from
/// before the shrink, so uninstall can grow it back and no second run
/// shrinks it again.
#[test]
fn a_stop_in_the_shrink_leaves_the_store_on_record() {
    let mut mac = Recorded::m5();
    mac.resize_fails = true;
    assert!(partition(&mut mac, REC, NOW).is_err());
    assert_eq!(parse(&mac.files[REC]).unwrap().store, Some(store(&mac).uuid));
    mac.resize_fails = false;
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::ShrunkAlready(store(&mac).uuid))));
}

/// A run that stopped after the shrink and before any partition recorded
/// only the store: another run must not shrink macOS a second time.
#[test]
fn a_store_alone_on_record_stops_a_second_shrink() {
    let mut mac = Recorded::m5();
    let r = Record { store: Some(store(&mac).uuid), ..Default::default() };
    mac.put_record(REC, render(&r));
    let before = mac.parts.clone();
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::ShrunkAlready(store(&mac).uuid))));
    assert!(mac.logged.iter().any(|l| l.contains("run `sudo nonos-install-mac uninstall` first")));
    assert_eq!(mac.parts, before);
    assert!(!mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition")));
}

/// The record holds the store and the size it had, written before the
/// shrink; nothing is made, so nothing else is on it.
#[test]
fn a_resize_diskutil_refuses_adds_nothing_and_records_the_store_and_size() {
    let mut mac = Recorded::m5();
    mac.resize_fails = true;
    let before = mac.parts.clone();
    assert_eq!(partition(&mut mac, REC, NOW), Err(Stop::Command("diskutil apfs resizeContainer")));
    assert_eq!(mac.parts, before);
    assert!(!mac.ran.iter().any(|c| c.contains("addPartition")));
    let r = parse(&mac.files[REC]).unwrap();
    let s = store(&mac);
    assert_eq!(r, Record { store: Some(s.uuid), store_size: Some(s.size), ..Default::default() });
}

/// A stop after the shrink reads the group of macOS again and tells the owner
/// the container is still shrunk and how to restore it; uninstall does.
#[test]
fn a_stop_after_the_shrink_says_how_to_restore_macos() {
    let mut mac = Recorded::m5();
    let (vols, before) = (mac.vols.clone(), mac.parts.clone());
    mac.part_fails = true;
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Command("diskutil addPartition")));
    let said = "macOS's container is shrunk; run `sudo nonos-install-mac uninstall` to restore it";
    assert!(mac.logged.iter().any(|l| l == said), "{:?}", mac.logged);
    let reads = mac.ran.iter().filter(|c| c.as_str() == "diskutil apfs list -plist").count();
    assert_eq!(reads, 2, "macOS's group is read before the shrink and after the stop");
    assert_eq!(parse(&mac.files[REC]).unwrap().store, Some(store(&mac).uuid));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!((mac.parts.clone(), mac.vols.clone()), (before, vols));
}

/// A record that cannot be written leaves nothing for uninstall to follow,
/// so the owner is given the exact commands for what is on disk then, and
/// is never told uninstall will restore it.
#[test]
fn an_unrecorded_step_names_exactly_what_to_undo() {
    let steps = |mac: &Recorded| -> Vec<String> {
        mac.logged
            .iter()
            .filter_map(|l| l.strip_prefix("  sudo diskutil "))
            .map(str::to_owned)
            .collect()
    };
    let unrecorded = Err(Stop::Command("writing the install record"));
    // The store is on record, in both copies, the boot area added but not.
    let mut mac = Recorded::m5();
    mac.writes_ok = Some(2);
    assert_eq!(partition(&mut mac, REC, NOW), unrecorded);
    assert_eq!(steps(&mac), ["eraseVolume free free disk0s3", "apfs resizeContainer disk0s2 0"]);
    // All but the last area on record, and the last added but not.
    let mut mac = Recorded::m5();
    mac.writes_ok = Some(8);
    assert_eq!(partition(&mut mac, REC, NOW), unrecorded);
    let mut undo: Vec<String> =
        (3..=6).rev().map(|n| format!("eraseVolume free free disk0s{n}")).collect();
    undo.push("apfs resizeContainer disk0s2 0".into());
    assert_eq!(steps(&mac), undo);
    // One hint, not two that disagree: the record cannot hold it, so no
    // uninstall is offered.
    assert!(!mac.logged.iter().any(|l| l.contains("uninstall")), "{:?}", mac.logged);
    // Nothing written before the shrink: nothing shrunk, nothing to undo.
    let mut mac = Recorded::m5();
    mac.fail_writes = true;
    assert_eq!(partition(&mut mac, REC, NOW), unrecorded);
    assert!(steps(&mac).is_empty() && !mac.ran.iter().any(|c| c.contains("resizeContainer")));
}

#[test]
fn uninstall_erases_the_recorded_areas_and_grows_macos_back() {
    let mut mac = Recorded::m5();
    let (vols, before) = (mac.vols.clone(), mac.parts.clone());
    partition(&mut mac, REC, NOW).unwrap();
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    let tail: Vec<&String> =
        mac.ran.iter().filter(|c| c.contains("eraseVolume") || c.ends_with(" 0")).collect();
    assert_eq!(
        tail,
        [
            "diskutil eraseVolume free free disk0s6",
            "diskutil eraseVolume free free disk0s5",
            "diskutil eraseVolume free free disk0s4",
            "diskutil eraseVolume free free disk0s3",
            "diskutil apfs resizeContainer disk0s2 0",
        ]
    );
    assert_eq!((mac.parts.clone(), mac.vols.clone()), (before, vols));
    assert_eq!(parse(&mac.files[REC]).unwrap(), Record::default());
}

#[test]
fn a_recorded_partition_that_is_not_nonos_type_is_never_erased() {
    let mut mac = Recorded::m5();
    let recovery =
        mac.parts.iter().find(|p| p.content == "Apple_APFS_Recovery").unwrap().uuid.clone();
    let r = Record { store: Some(store(&mac).uuid), boot: Some(recovery), ..Default::default() };
    mac.put_record(REC, render(&r));
    let before = mac.parts.clone();
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::NotOurs("disk0s3".into()))));
    assert_eq!(mac.parts, before);
    assert!(!mac.ran.iter().any(|c| c.contains("eraseVolume") || c.contains("resizeContainer")));
}

/// addPartition made the boot area but the list could not be read just
/// after: the stop reads the disk again, finds the NONOS-type partition on
/// the store disk and records it, so uninstall erases it and macOS grows
/// back past where it was.
#[test]
fn a_partition_made_but_not_seen_is_found_by_type_and_recorded() {
    let mut mac = Recorded::m5();
    let (vols, before) = (mac.vols.clone(), mac.parts.clone());
    mac.list_fails_after_add = true;
    assert!(partition(&mut mac, REC, NOW).is_err());
    let boot = mac.parts.iter().find(|p| p.content == Area::Boot.kind()).unwrap().uuid.clone();
    assert_eq!(parse(&mac.files[REC]).unwrap().boot, Some(boot));
    let said = "macOS's container is shrunk; run `sudo nonos-install-mac uninstall` to restore it";
    assert!(mac.logged.iter().any(|l| l == said), "{:?}", mac.logged);
    mac.list_fails_after_add = false;
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!((mac.parts.clone(), mac.vols.clone()), (before, vols));
}

/// A NONOS-type partition on the disk that no record names (left by an
/// earlier install whose record is gone) stops partition before anything
/// runs: it could not be told from one this run adds.
#[test]
fn an_unrecorded_nonos_partition_stops_partition_before_anything_runs() {
    let mut mac = Recorded::m5();
    mac.foreign_after("disk0s2");
    let at = mac.parts.iter().position(|p| p.device == "disk0s3").unwrap();
    mac.parts[at].content = Area::Data.kind().into();
    let before = mac.parts.clone();
    let r = partition(&mut mac, REC, NOW);
    assert_eq!(r, Err(Stop::Refused(Refusal::AlreadyThere("disk0s3".into()))));
    assert_eq!(mac.parts, before);
    assert!(!mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition")));
    assert!(!mac.files.contains_key(REC), "nothing recorded");
}
