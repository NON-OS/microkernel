// NONOS Operating System (AGPL-3.0-or-later)
//! Each line the copy of the root has and that of the person dropped stops an
//! adoption by itself, while what it names is on the disk, and says which.

use super::fixture::*;
use super::flow_tests::{NONOS, REC};
use crate::adopt_check::{refusal, Disk};
use crate::adopt_dropped::dropped;
use crate::apfs::containers;
use crate::apfs_groups::members;
use crate::area::Area;
use crate::disks::Partition;
use crate::record::{render, Record};
use crate::records::{load, ROOT_RECORD};

fn part(device: &str, size: u64, content: &str) -> Partition {
    let (device, content) = (device.to_owned(), content.to_owned());
    Partition { uuid: format!("UUID-{device}"), device, size, content }
}

/// What stops `user` beside `root` where the store of macOS is disk0s2.
fn stops(user: &Record, root: &Record, parts: &[Partition]) -> Option<String> {
    let vols = [MACOS.as_slice(), &NONOS].concat();
    let cs = containers(&apfs_list(&vols, 0, None)).unwrap();
    let ms = members(&volume_groups(&vols)).unwrap();
    let macos_store = Some("disk0s2");
    dropped(
        user,
        root,
        &Disk { cs: &cs, ms: &ms, parts, default_group: DEFAULT_GROUP, macos_store },
    )
}

#[test]
fn a_volume_or_group_still_there_is_named() {
    let (v, none) = (uuid_of("disk3s7"), Record::default());
    let volume = Record { volume: Some(v.clone()), ..Default::default() };
    let group = Record { group: Some(NONOS_GROUP.into()), ..Default::default() };
    assert_eq!(stops(&none, &volume, &[]), Some(v));
    assert_eq!(stops(&none, &group, &[]), Some(NONOS_GROUP.into()));
    assert_eq!(stops(&volume, &volume, &[]), None);
    let gone = Record { volume: Some(uuid_of("disk3s30")), ..Default::default() };
    assert_eq!(stops(&none, &gone, &[]), None);
}

#[test]
fn a_nonos_partition_on_the_disk_of_macos_is_named_and_one_elsewhere_is_not() {
    let none = Record::default();
    let store = part("disk0s2", 100, "Apple_APFS");
    let usb = part("disk4s1", 9, Area::Boot.kind());
    let ours = part("disk0s3", 9, Area::Boot.kind());
    let there = [usb.clone(), store.clone(), ours];
    assert_eq!(stops(&none, &none, &there), Some("disk0s3".into()));
    assert_eq!(stops(&none, &none, &[usb, store]), None);
}

#[test]
fn a_store_short_of_its_size_is_named_and_a_whole_one_is_not() {
    let none = Record::default();
    let root = Record { store_size: Some(100), ..Default::default() };
    for (size, said) in [(99, Some("store-size".to_owned())), (100, None), (101, None)] {
        assert_eq!(stops(&none, &root, &[part("disk0s2", size, "Apple_APFS")]), said, "{size}");
    }
}

#[test]
fn the_group_macos_runs_from_is_never_adopted_whatever_its_volumes_are_called() {
    let cs = containers(&apfs_list(&NONOS, 0, None)).unwrap();
    let ms = members(&volume_groups(&NONOS)).unwrap();
    let user = Record { group: Some(NONOS_GROUP.into()), ..Default::default() };
    let on = |default_group| {
        refusal(
            &user,
            None,
            &Disk { cs: &cs, ms: &ms, parts: &[], default_group, macos_store: None },
        )
    };
    assert_eq!(on(DEFAULT_GROUP), None);
    assert_eq!(on(NONOS_GROUP), Some(NONOS_GROUP.into()));
    assert_eq!(on(&NONOS_GROUP.to_lowercase()), Some(NONOS_GROUP.into()));
}

#[test]
fn a_person_with_no_copy_is_not_asked_whether_it_is_right() {
    for alone in [REC, ROOT_RECORD] {
        let mut mac = Recorded::new(&MACOS, 0, true);
        let volume = Some(uuid_of("disk3s7"));
        let r = Record { volume, ..Default::default() };
        mac.files.insert(alone.into(), render(&r).into_bytes());
        assert!(load(&mut mac, REC).is_err());
        let asked = mac.logged.iter().any(|l| l.starts_with("if your copy is right"));
        assert_eq!(asked, alone == REC, "{:?}", mac.logged);
    }
}
