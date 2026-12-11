// NONOS Operating System (AGPL-3.0-or-later)
//! The three commands on a recorded Mac: the volume added only to the
//! running container, only with a backup and 60 GB free, and recorded;
//! the group of macOS read the same after the add; nothing written before
//! boot.bin verifies; the default group never in any command run or file
//! written.

use super::fixture::*;
use super::verify_tests::{object, test_keys};
use crate::flow::{Stop, DIR};
use crate::flow_prepare::prepare;
use crate::flow_stage::stage;
use crate::guard::{Refusal, MIN_FREE};
use crate::record::{parse, Record};
use crate::verify::sha256_hex;

pub const REC: &str = "/Users/o/Library/Application Support/NONOS/install-record.txt";

pub const NONOS: [Vol; 2] = [
    ("disk3s7", "NONOS - Data", &["Data"], Some(NONOS_GROUP), Some("/Volumes/NONOS - Data")),
    ("disk3s8", "NONOS", &["System"], Some(NONOS_GROUP), None),
];

pub fn record(mac: &mut Recorded, volume: Option<&str>, group: Option<&str>) {
    let r = Record {
        volume: volume.map(uuid_of),
        group: group.map(str::to_owned),
        ..Default::default()
    };
    mac.put_record(REC, crate::record::render(&r));
}

pub fn never_names_default(mac: &Recorded) {
    for c in &mac.ran {
        assert!(!c.contains(DEFAULT_GROUP), "{c}");
        // macOS System and Data volumes, as on the M5.
        let names_macos = c.contains("disk3s1") || c.contains("disk3s5");
        assert!(!names_macos || c.starts_with("diskutil info"), "{c}");
    }
    for (path, bytes, _) in &mac.written {
        assert!(!String::from_utf8_lossy(bytes).contains(DEFAULT_GROUP), "{path}");
    }
}

#[test]
fn prepare_adds_and_records_the_volume_in_the_running_container() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    assert_eq!(prepare(&mut mac, false, REC), Ok(()));
    let adds: Vec<_> = mac.ran.iter().filter(|c| c.contains("addVolume")).collect();
    assert_eq!(adds, ["diskutil apfs addVolume disk3 APFS NONOS"]);
    assert_eq!(mac.ran.iter().filter(|c| *c == "diskutil apfs list -plist").count(), 2);
    assert!(!mac.ran.iter().any(|c| c.contains("erase") || c.contains("resize")));
    let r = parse(&mac.files[REC]).unwrap();
    assert_eq!(r, Record { volume: Some(uuid_of("disk3s7")), group: None, ..Default::default() });
    never_names_default(&mac);
}

#[test]
fn prepare_refuses_without_a_backup_or_room_or_twice() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, false);
    assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Refused(Refusal::NoBackup)));
    let mut waived = Recorded::new(&MACOS, MIN_FREE, false);
    assert_eq!(prepare(&mut waived, true, REC), Ok(()));
    assert_eq!(
        prepare(&mut waived, true, REC),
        Err(Stop::Refused(Refusal::AlreadyThere(REC.into())))
    );
    let mut small = Recorded::new(&MACOS, MIN_FREE - 1, true);
    let r = prepare(&mut small, false, REC);
    assert_eq!(r, Err(Stop::Refused(Refusal::TooLittleFree { free: MIN_FREE - 1 })));
    let mut there = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE * 2, true);
    let r = prepare(&mut there, false, REC);
    assert_eq!(r, Err(Stop::Refused(Refusal::AlreadyThere("disk3s7".into()))));
    for m in [&mac, &there, &small] {
        assert!(!m.ran.iter().any(|c| c.contains("addVolume")));
    }
}

#[test]
fn prepare_records_the_volume_before_it_stops_on_a_changed_macos_group() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.tamper = true;
    assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Refused(Refusal::DefaultChanged)));
    let r = parse(&mac.files[REC]).unwrap();
    assert_eq!(r.volume, Some(uuid_of("disk3s7")), "recorded, so uninstall can remove it");
    assert_eq!(crate::flow_uninstall::uninstall(&mut mac, REC), Ok(()));
    assert!(!mac.vols.iter().any(|v| v.1 == "NONOS"));
}

#[test]
fn a_volume_that_cannot_be_recorded_is_named_with_the_command_that_removes_it() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.fail_writes = true;
    assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Command("writing the install record")));
    assert!(mac.ran.iter().any(|c| c.contains("addVolume")));
    let want = format!("diskutil apfs deleteVolume {}", uuid_of("disk3s7"));
    assert!(mac.logged.iter().any(|l| l.contains(&want)), "{:?}", mac.logged);
}

fn staged(mac: &mut Recorded, seed: u8) -> Result<String, Stop> {
    let k = test_keys(seed);
    let o = object();
    stage(mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "test", REC)
}

#[test]
fn stage_writes_the_verified_object_script_and_record_for_nonos_group() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    assert_eq!(staged(&mut mac, 7), Ok(NONOS_GROUP.to_owned()));
    let dir = format!("/Volumes/NONOS - Data/{DIR}");
    let paths: Vec<&str> = mac.written.iter().map(|w| w.0.as_str()).collect();
    let boot = format!("{dir}/boot.bin");
    let script = format!("{dir}/recovery.sh");
    let copy = format!("{dir}/install-record.txt");
    assert_eq!(paths, [crate::records::ROOT_RECORD, REC, &boot, &script, &copy]);
    assert_eq!(mac.written[2].1, object());
    assert!(mac.written[3].2, "the script is executable");
    assert!(String::from_utf8_lossy(&mac.written[3].1).contains(NONOS_GROUP));
    let r = parse(&mac.files[REC]).unwrap();
    assert_eq!(r.group.as_deref(), Some(NONOS_GROUP));
    let script_sha = sha256_hex(&mac.written[2].1);
    assert!(mac.logged.iter().any(|l| l.contains(&script_sha)), "the script's SHA-256 is said");
    assert!(mac.ran.contains(&format!("make folder {dir}")), "the folder made through files.rs");
    assert!(!mac.ran.iter().any(|c| c.starts_with("mkdir")), "never by mkdir, which follows links");
    never_names_default(&mac);
}

#[test]
fn stage_runs_nothing_before_the_object_verifies() {
    let k = test_keys(8);
    let o = object();
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    let mut sig = k.sign(&o);
    sig[50] ^= 1;
    let r = stage(&mut mac, &o, &sha256_hex(&o), &sig, &k.keys(), "t", REC);
    assert!(matches!(r, Err(Stop::Verify(_))));
    assert!(mac.ran.is_empty() && mac.written.is_empty());
}

#[test]
fn stage_refuses_volumes_it_did_not_add_and_unlocks_a_locked_one() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    assert_eq!(staged(&mut mac, 9), Err(Stop::Refused(Refusal::NoRecord)));
    record(&mut mac, Some("disk3s5"), None);
    assert_eq!(staged(&mut mac, 9), Err(Stop::Refused(Refusal::NotOurs("disk3s7".into()))));
    assert!(mac.written.is_empty());
    let mut locked = NONOS;
    locked[0].4 = None;
    let mut mac = Recorded::new(&[MACOS.as_slice(), &locked].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    mac.unlock_mounts = Some("/Volumes/NONOS - Data");
    assert!(staged(&mut mac, 9).is_ok());
    assert!(mac.ran.iter().any(|c| c == "diskutil apfs unlockVolume disk3s7 (asks)"));
    let bare: [Vol; 1] = [("disk3s7", "NONOS", &[], None, None)];
    let mut mac = Recorded::new(&[MACOS.as_slice(), &bare].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    assert_eq!(staged(&mut mac, 9), Err(Stop::Refused(Refusal::NoGroupYet)));
}

#[test]
fn an_add_that_fails_yet_made_the_volume_records_it_and_says_how_to_remove_it() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.add_fails = Some(true);
    assert_eq!(prepare(&mut mac, false, REC), Err(Stop::Command("diskutil apfs addVolume")));
    assert_eq!(parse(&mac.files[REC]).unwrap().volume, Some(uuid_of("disk3s7")));
    let want = format!("diskutil apfs deleteVolume {}", uuid_of("disk3s7"));
    assert!(mac.logged.iter().any(|l| l.contains(&want)), "{:?}", mac.logged);
    assert_eq!(crate::flow_uninstall::uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.vols, MACOS.to_vec());
    let mut none = Recorded::new(&MACOS, MIN_FREE, true);
    none.add_fails = Some(false);
    assert_eq!(prepare(&mut none, false, REC), Err(Stop::Command("diskutil apfs addVolume")));
    assert!(!none.files.contains_key(REC), "nothing made, nothing recorded");
}

#[test]
fn a_data_volume_that_is_not_nonos_once_unlocked_is_never_written() {
    let mut locked = NONOS;
    locked[0].4 = None;
    let mut mac = Recorded::new(&[MACOS.as_slice(), &locked].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), None);
    mac.unlock_mounts = Some("/Volumes/Untitled");
    mac.unlock_swaps = true;
    assert_eq!(staged(&mut mac, 10), Err(Stop::Refused(Refusal::NotOurs("disk3s7".into()))));
    assert!(
        !mac.written.iter().any(|w| w.0.starts_with("/Volumes")),
        "{:?}",
        mac.written.iter().map(|w| &w.0).collect::<Vec<_>>()
    );
}
