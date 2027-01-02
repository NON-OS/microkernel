// NONOS Operating System (AGPL-3.0-or-later)
//! `stage` and `uninstall` at their stops: two volumes named NONOS that are
//! not one install, a data volume that is another once it is unlocked, a
//! record that cannot be written, and which files are made to run.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use super::hooked::Hooked;
use super::verify_tests::{object, test_keys};
use crate::adopt::adopt;
use crate::flow::Stop;
use crate::flow_stage::stage;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};
use crate::mac::{Mac, Ran};
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;
use crate::verify::sha256_hex;

const OTHER: &str = "11111111-2222-4333-8444-555555555555";
const UNWRITTEN: Stop = Stop::Command("writing the install record");

fn staged<M: Mac>(mac: &mut M) -> Result<String, Stop> {
    let (k, o) = (test_keys(9), object());
    stage(mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "test", REC)
}

fn installed(nonos: [Vol; 2]) -> Recorded {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &nonos].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    mac
}

#[test]
fn a_system_and_a_data_volume_of_two_groups_are_not_one_install() {
    let mut nonos = NONOS;
    nonos[1].3 = Some(OTHER);
    let mut mac = installed(nonos);
    let apart = "the NONOS system and data volumes are in different groups";
    assert_eq!(staged(&mut mac), Err(Stop::Unreadable(apart)));
    assert!(mac.written.is_empty());
}

#[test]
fn a_data_volume_in_another_group_once_unlocked_is_never_written() {
    let mut nonos = NONOS;
    nonos[0].4 = None;
    let mut mac = installed(nonos);
    let at = |m: &mut Recorded, c: &str| {
        let unlocks = c.contains("unlockVolume");
        if unlocks {
            let v = m.vols.iter_mut().find(|v| v.0 == "disk3s7").unwrap();
            (v.3, v.4) = (Some(OTHER), Some("/Volumes/NONOS - Data"));
        }
        unlocks.then(|| Ran { ok: true, out: Vec::new() })
    };
    let r = staged(&mut Hooked { mac: &mut mac, at });
    assert_eq!(r, Err(Stop::Refused(Refusal::NotOurs("disk3s7".into()))));
    assert!(!mac.written.iter().any(|w| w.0.starts_with("/Volumes/")));
}

#[test]
fn a_data_volume_is_mounted_by_itself_only_where_unlocking_did_not() {
    for unlocks in [Some("/Volumes/NONOS - Data"), None] {
        let mut nonos = NONOS;
        nonos[0].4 = None;
        let mut mac = installed(nonos);
        mac.unlock_mounts = unlocks;
        assert_eq!(staged(&mut mac).is_ok(), unlocks.is_some());
        let mounted = mac.ran.iter().any(|c| c == "diskutil mount disk3s7");
        assert_eq!(mounted, unlocks.is_none());
    }
}

#[test]
fn only_the_script_is_made_to_run() {
    let mut mac = installed(NONOS);
    mac.chip = (true, "Apple M5\n");
    staged(&mut mac).unwrap();
    let runs: Vec<&str> =
        mac.written.iter().filter(|w| w.2).map(|w| w.0.rsplit('/').next().unwrap()).collect();
    assert_eq!(runs, ["recovery.sh"]);
    for name in ["/boot.bin", "/stage1.macho", "/install-record.txt"] {
        assert!(mac.written.iter().any(|w| w.0.ends_with(name)), "{name}");
    }
}

#[test]
fn a_record_that_cannot_be_written_is_the_stop() {
    for refuses in [REC, ROOT_RECORD] {
        let mut mac = installed(NONOS);
        mac.refuses = Some(refuses);
        assert_eq!(staged(&mut mac), Err(UNWRITTEN));
        assert!(!mac.written.iter().any(|w| w.0.starts_with("/Volumes/")));
    }
    let mut mac = installed(NONOS);
    let r = Record { volume: None, group: Some(NONOS_GROUP.into()), ..Default::default() };
    mac.files.insert(REC.into(), render(&r).into_bytes());
    mac.files.remove(ROOT_RECORD);
    mac.refuses = Some(ROOT_RECORD);
    assert_eq!(adopt(&mut mac, REC), Err(UNWRITTEN));
}

#[test]
fn an_empty_record_has_nothing_to_uninstall() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.put_record(REC, render(&Record::default()));
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::NoRecord)));
    assert!(mac.ran.is_empty(), "{:?}", mac.ran);
}
