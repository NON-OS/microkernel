// NONOS Operating System (AGPL-3.0-or-later)
//! The installer on the M5 of the owner, from its recorded diskutil output: the
//! recordings read as they are; the NONOS volume goes only into macOS
//! container; and the two group-less volumes beside macOS, one named
//! NONOS-DECOY (its real name begins with NONOS) and another user volume, are
//! never selected, by prepare or by either branch of uninstall.

use super::fixture::*;
use super::flow_tests::REC;
use crate::apfs::{containers, info};
use crate::apfs_groups::members;
use crate::flow::Stop;
use crate::flow_prepare::prepare;
use crate::flow_uninstall::uninstall;
use crate::guard::Refusal;

const DECOY: &str = "disk3s7";
const USER: &str = "disk3s8";

#[test]
fn the_recordings_read_as_they_are() {
    let cs = containers(M5_APFS_LIST).unwrap();
    let refs: Vec<&str> = cs.iter().map(|c| c.reference.as_str()).collect();
    assert_eq!(refs, ["disk1", "disk2", "disk3"]);
    let mac = cs.iter().find(|c| c.reference == "disk3").unwrap();
    assert_eq!((mac.ceiling, mac.free), (994_610_155_520, 564_494_880_768));
    let decoy = mac.volumes.iter().find(|v| v.device == DECOY).unwrap();
    assert!(decoy.name.starts_with("NONOS") && decoy.roles.is_empty() && decoy.filevault);
    let ms = members(M5_GROUPS).unwrap();
    let roles: Vec<(&str, &str)> =
        ms.iter().map(|m| (m.device.as_str(), m.role.as_str())).collect();
    assert_eq!(roles, [("disk3s1", "System"), ("disk3s5", "Data")]);
    assert!(ms.iter().all(|m| m.group == M5_GROUP));
    let root = info(M5_ROOT).unwrap();
    assert_eq!(root.device, "disk3s1s1", "the root is the sealed snapshot");
    assert_eq!(root.group.as_deref(), Some(M5_GROUP), "and it names macOS's group itself");
    assert_eq!(
        (root.mount.as_deref(), root.filevault, root.container.as_str()),
        (Some("/"), true, "disk3")
    );
}

#[test]
fn prepare_adds_nonos_to_macos_container_and_leaves_the_decoy_and_the_user_volume() {
    let mut mac = Recorded::m5();
    let before = mac.vols.clone();
    assert_eq!(prepare(&mut mac, false, REC), Ok(()));
    let adds: Vec<_> = mac.ran.iter().filter(|c| c.contains("addVolume")).collect();
    assert_eq!(adds, ["diskutil apfs addVolume disk3 APFS NONOS"]);
    assert_eq!(mac.vols[..before.len()], before[..], "every recorded volume as it was");
    assert_eq!(mac.vols.last().unwrap().0, "disk3s9");
    let r = crate::record::parse(&mac.files[REC]).unwrap();
    assert_eq!(r.volume, Some(uuid_of("disk3s9")));
    for c in &mac.ran {
        assert!(!c.contains(DECOY) && !c.contains(USER) || c.starts_with("diskutil info"), "{c}");
    }
}

#[test]
fn uninstall_of_the_added_volume_leaves_the_decoy_and_the_user_volume() {
    let mut mac = Recorded::m5();
    let before = mac.vols.clone();
    prepare(&mut mac, false, REC).unwrap();
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    let deletes: Vec<_> = mac.ran.iter().filter(|c| c.contains("delete")).cloned().collect();
    assert_eq!(deletes, [format!("diskutil apfs deleteVolume {}", uuid_of("disk3s9"))]);
    assert_eq!(mac.vols, before);
}

#[test]
fn uninstall_of_the_nonos_group_leaves_the_decoy_and_the_user_volume() {
    let mut mac = Recorded::m5();
    let before = mac.vols.clone();
    mac.vols.push(("disk3s9", "NONOS - Data", &["Data"], Some(NONOS_GROUP), None));
    mac.vols.push(("disk3s10", "NONOS", &["System"], Some(NONOS_GROUP), None));
    let r = crate::record::Record {
        volume: Some(uuid_of("disk3s9")),
        group: Some(NONOS_GROUP.into()),
        ..Default::default()
    };
    mac.put_record(REC, crate::record::render(&r));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    let deletes: Vec<_> = mac.ran.iter().filter(|c| c.contains("delete")).cloned().collect();
    assert_eq!(deletes, [format!("diskutil apfs deleteVolumeGroup {NONOS_GROUP}")]);
    assert_eq!(mac.vols, before);
}

#[test]
fn a_record_naming_the_decoy_or_macos_group_removes_nothing() {
    let mut mac = Recorded::m5();
    let decoy =
        crate::record::Record { volume: Some(uuid_of(DECOY)), group: None, ..Default::default() };
    mac.put_record(REC, crate::record::render(&decoy));
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::NotOurs(DECOY.into()))));
    let macos =
        crate::record::Record { volume: None, group: Some(M5_GROUP.into()), ..Default::default() };
    mac.put_record(REC, crate::record::render(&macos));
    assert_eq!(
        uninstall(&mut mac, REC),
        Err(Stop::Refused(Refusal::DefaultGroup(M5_GROUP.into())))
    );
    assert!(!mac.ran.iter().any(|c| c.contains("delete")));
}

#[test]
fn the_running_system_is_read_from_the_recorded_root_in_one_call() {
    let mut mac = Recorded::m5();
    let sys = crate::flow::running(&mut mac).unwrap();
    assert_eq!((sys.device.as_str(), sys.group.as_deref()), ("disk3s1s1", Some(M5_GROUP)));
    assert_eq!(mac.ran, ["diskutil info -plist /"], "the snapshot names its group: no fallback");
}

#[test]
fn prepare_names_no_volume_of_the_other_containers() {
    let mut mac = Recorded::m5();
    prepare(&mut mac, false, REC).unwrap();
    for c in mac.ran.iter().filter(|c| !c.starts_with("diskutil info")) {
        assert!(!c.contains("disk1") && !c.contains("disk2") && !c.contains("disk0"), "{c}");
    }
}

fn recorded_volume(mac: &mut Recorded, dev: &str) {
    let r = crate::record::Record { volume: Some(uuid_of(dev)), ..Default::default() };
    mac.put_record(REC, crate::record::render(&r));
}

#[test]
fn a_record_naming_the_decoy_the_user_volume_or_macos_data_removes_nothing() {
    for (dev, want) in [
        (DECOY, Refusal::NotOurs(DECOY.into())),
        (USER, Refusal::NotOurs(USER.into())),
        ("disk3s5", Refusal::DefaultGroup(M5_GROUP.into())),
        ("disk3s1", Refusal::DefaultGroup(M5_GROUP.into())),
    ] {
        let mut mac = Recorded::m5();
        let before = mac.vols.clone();
        recorded_volume(&mut mac, dev);
        assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(want)), "{dev}");
        assert!(!mac.ran.iter().any(|c| c.contains("delete")), "{dev}");
        assert_eq!(mac.vols, before);
    }
}

#[test]
fn stage_on_the_m5_writes_only_to_nonos_data_with_the_decoy_present() {
    let mut mac = Recorded::m5();
    prepare(&mut mac, false, REC).unwrap();
    // macOS installed onto the added volume: it became the data volume of NONOS.
    mac.vols.retain(|v| v.0 != "disk3s9");
    mac.vols.push((
        "disk3s9",
        "NONOS - Data",
        &["Data"],
        Some(NONOS_GROUP),
        Some("/Volumes/NONOS - Data"),
    ));
    mac.vols.push(("disk3s10", "NONOS", &["System"], Some(NONOS_GROUP), None));
    let k = super::verify_tests::test_keys(30);
    let o = super::verify_tests::object();
    let sha = crate::verify::sha256_hex(&o);
    let r = crate::flow_stage::stage(&mut mac, &o, &sha, &k.sign(&o), &k.keys(), "t", REC);
    assert_eq!(r, Ok(NONOS_GROUP.to_owned()));
    for (path, _, _) in &mac.written {
        let record = path == REC || path == crate::records::ROOT_RECORD;
        assert!(record || path.starts_with("/Volumes/NONOS - Data/"), "{path}");
    }
    for c in &mac.ran {
        assert!(!c.contains(DECOY) && !c.contains(USER) || c.starts_with("diskutil info"), "{c}");
    }
}

#[test]
fn a_volume_named_nonos_the_installer_did_not_make_is_never_taken() {
    let mut mac = Recorded::m5();
    mac.vols.push(("disk3s9", "NONOS", &[], None, None));
    assert_eq!(
        prepare(&mut mac, false, REC),
        Err(Stop::Refused(Refusal::AlreadyThere("disk3s9".into())))
    );
    // A recorded volume that does not exist is gone: the other NONOS is
    // still never taken.
    recorded_volume(&mut mac, "disk3s10");
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert!(!mac.ran.iter().any(|c| c.contains("delete") || c.contains("addVolume")));
}

#[test]
fn a_volume_mounted_over_the_staging_folder_is_never_written() {
    let mut mac = Recorded::m5();
    prepare(&mut mac, false, REC).unwrap();
    mac.vols.retain(|v| v.0 != "disk3s9");
    mac.vols.push((
        "disk3s9",
        "NONOS - Data",
        &["Data"],
        Some(NONOS_GROUP),
        Some("/Volumes/NONOS - Data"),
    ));
    mac.vols.push(("disk3s10", "NONOS", &["System"], Some(NONOS_GROUP), None));
    // Something in macOS mounts the decoy over the folder stage writes to.
    let decoy = mac.vols.iter_mut().find(|v| v.0 == DECOY).unwrap();
    decoy.4 = Some("/Volumes/NONOS - Data/nonos-install");
    let k = super::verify_tests::test_keys(31);
    let o = super::verify_tests::object();
    let sha = crate::verify::sha256_hex(&o);
    let r = crate::flow_stage::stage(&mut mac, &o, &sha, &k.sign(&o), &k.keys(), "t", REC);
    assert_eq!(r, Err(Stop::Command("writing to the NONOS data volume")));
    assert!(
        mac.written.iter().all(|w| w.0 == REC || w.0 == crate::records::ROOT_RECORD),
        "nothing on the decoy: {:?}",
        mac.written.iter().map(|w| &w.0).collect::<Vec<_>>()
    );
}
