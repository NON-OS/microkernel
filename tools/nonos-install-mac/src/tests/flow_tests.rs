// NONOS Operating System (AGPL-3.0-or-later)
//! The three commands on a recorded Mac: the volume added only to the
//! running container and only with a backup and 60 GB free; nothing written
//! before boot.bin verifies; the default group never in any command run or
//! file written; uninstall deleting the NONOS volumes alone.

use super::fixture::*;
use super::verify_tests::{object, test_keys};
use crate::flow::{prepare, Stop, DIR};
use crate::flow_stage::{stage, uninstall};
use crate::guard::{Refusal, MIN_FREE};
use crate::verify::sha256_hex;

const NONOS: [Vol; 2] = [
    ("disk3s7", "NONOS - Data", &["Data"], Some(NONOS_GROUP), Some("/Volumes/NONOS - Data")),
    ("disk3s8", "NONOS", &["System"], Some(NONOS_GROUP), None),
];

fn never_names_default(mac: &Recorded) {
    for c in &mac.ran {
        assert!(!c.contains(DEFAULT_GROUP), "{c}");
        assert!(
            !c.contains("disk3s1") && !c.contains("disk3s3") || c.starts_with("diskutil info"),
            "{c}"
        );
    }
    for (path, bytes, _) in &mac.written {
        assert!(!String::from_utf8_lossy(bytes).contains(DEFAULT_GROUP), "{path}");
    }
}

#[test]
fn prepare_adds_the_volume_to_the_running_container_and_lists_before_and_after() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    assert_eq!(prepare(&mut mac, false), Ok(()));
    let adds: Vec<_> = mac.ran.iter().filter(|c| c.contains("addVolume")).collect();
    assert_eq!(adds, ["diskutil apfs addVolume disk3 APFS NONOS"]);
    assert_eq!(mac.ran.iter().filter(|c| *c == "diskutil apfs list -plist").count(), 2);
    assert!(!mac.ran.iter().any(|c| c.contains("erase") || c.contains("resize")));
    never_names_default(&mac);
}

#[test]
fn prepare_refuses_without_a_backup_or_room_or_twice() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, false);
    assert_eq!(prepare(&mut mac, false), Err(Stop::Refused(Refusal::NoBackup)));
    let mut waived = Recorded::new(&MACOS, MIN_FREE, false);
    assert_eq!(prepare(&mut waived, true), Ok(()));
    let mut small = Recorded::new(&MACOS, MIN_FREE - 1, true);
    assert_eq!(
        prepare(&mut small, false),
        Err(Stop::Refused(Refusal::TooLittleFree { free: MIN_FREE - 1 }))
    );
    let again = [MACOS.as_slice(), &NONOS].concat();
    let mut mac = Recorded::new(&again, MIN_FREE * 2, true);
    assert_eq!(
        prepare(&mut mac, false),
        Err(Stop::Refused(Refusal::AlreadyThere("disk3s7".into())))
    );
    for m in [&mac, &small] {
        assert!(!m.ran.iter().any(|c| c.contains("addVolume")));
    }
}

#[test]
fn stage_writes_the_verified_object_and_the_script_for_nonos_group() {
    let k = test_keys(7);
    let o = object();
    let vols = [MACOS.as_slice(), &NONOS].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    let got = stage(&mut mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "test");
    assert_eq!(got, Ok(NONOS_GROUP.to_owned()));
    let dir = format!("/Volumes/NONOS - Data/{DIR}");
    assert_eq!(mac.written[0], (format!("{dir}/boot.bin"), o.clone(), false));
    assert_eq!(mac.written[1].0, format!("{dir}/recovery.sh"));
    assert!(mac.written[1].2, "the script is executable");
    assert!(String::from_utf8_lossy(&mac.written[1].1).contains(NONOS_GROUP));
    never_names_default(&mac);
}

#[test]
fn stage_runs_nothing_before_the_object_verifies() {
    let k = test_keys(8);
    let o = object();
    let vols = [MACOS.as_slice(), &NONOS].concat();
    let mut mac = Recorded::new(&vols, MIN_FREE, true);
    let mut sig = k.sign(&o);
    sig[50] ^= 1;
    assert!(matches!(
        stage(&mut mac, &o, &sha256_hex(&o), &sig, &k.keys(), "t"),
        Err(Stop::Verify(_))
    ));
    assert!(mac.ran.is_empty() && mac.written.is_empty());
}

#[test]
fn stage_unlocks_a_locked_data_volume_and_refuses_before_macos_is_installed() {
    let k = test_keys(9);
    let o = object();
    let mut locked = NONOS;
    locked[0].4 = None;
    let mut mac = Recorded::new(&[MACOS.as_slice(), &locked].concat(), MIN_FREE, true);
    mac.unlock_mounts = Some("/Volumes/NONOS - Data");
    assert!(stage(&mut mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "t").is_ok());
    assert!(mac.ran.iter().any(|c| c == "diskutil apfs unlockVolume disk3s7 (asks)"));
    let bare = [MACOS.as_slice(), &[("disk3s7", "NONOS", &[] as &[&str], None, None)]].concat();
    let mut mac = Recorded::new(&bare, MIN_FREE, true);
    let r = stage(&mut mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "t");
    assert_eq!(r, Err(Stop::Refused(Refusal::NoGroupYet)));
    assert!(mac.written.is_empty());
}

#[test]
fn uninstall_deletes_the_nonos_volumes_alone() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    assert_eq!(uninstall(&mut mac), Ok(()));
    let deletes: Vec<_> = mac.ran.iter().filter(|c| c.contains("deleteVolume")).cloned().collect();
    assert_eq!(
        deletes,
        ["diskutil apfs deleteVolume disk3s7", "diskutil apfs deleteVolume disk3s8"]
    );
    assert_eq!(mac.vols, MACOS.to_vec());
    never_names_default(&mac);
}

#[test]
fn uninstall_refuses_a_nonos_named_volume_in_the_default_group() {
    let mut odd = NONOS;
    odd[1].3 = Some(DEFAULT_GROUP);
    let mut mac = Recorded::new(&[MACOS.as_slice(), &odd].concat(), MIN_FREE, true);
    assert_eq!(uninstall(&mut mac), Err(Stop::Refused(Refusal::DefaultGroup("disk3s8".into()))));
    assert!(!mac.ran.iter().any(|c| c.contains("deleteVolume")));
}
