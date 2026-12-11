// NONOS Operating System (AGPL-3.0-or-later)
//! `uninstall --adopt-user-record`: the copy of a person left without root is
//! adopted only when it names what the installer makes on the disk now, so
//! uninstall can go on; one naming the group of macOS, another volume, another
//! store or a partition of another type is refused and the copy of the root is
//! never written. The stop that needs it names the exact command.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use crate::adopt::adopt;
use crate::flow::Stop;
use crate::flow_uninstall::uninstall;
use crate::guard::{Refusal, MIN_FREE};
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;

fn alone(mac: &mut Recorded, r: &Record) {
    mac.put_record(REC, render(r));
    mac.files.remove(ROOT_RECORD);
}

#[test]
fn a_stop_on_differing_copies_names_the_adopting_command() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut mac, Some("disk3s7"), Some(NONOS_GROUP));
    mac.files.remove(ROOT_RECORD);
    assert_eq!(uninstall(&mut mac, REC), Err(Stop::Refused(Refusal::RecordsDiffer)));
    let said = mac.logged.join("\n");
    assert!(said.contains("`sudo nonos-install-mac uninstall --adopt-user-record`"), "{said}");
}

#[test]
fn the_persons_copy_of_a_real_install_is_adopted_and_uninstall_goes_on() {
    let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    let (volume, group) = (Some(uuid_of("disk3s7")), Some(NONOS_GROUP.into()));
    let r = Record { volume, group, ..Default::default() };
    alone(&mut mac, &r);
    assert_eq!(adopt(&mut mac, REC), Ok(()));
    assert_eq!(mac.files[ROOT_RECORD], mac.files[REC]);
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.vols, MACOS.to_vec());
}

#[test]
fn a_copy_naming_macos_or_another_volume_is_never_adopted() {
    let mut odd = NONOS;
    odd[1].1 = "Projects";
    let cases = [
        (NONOS, Record { group: Some(DEFAULT_GROUP.into()), ..Default::default() }),
        (odd, Record { group: Some(NONOS_GROUP.into()), ..Default::default() }),
        (NONOS, Record { volume: Some(uuid_of("disk3s5")), ..Default::default() }),
    ];
    for (nonos, r) in cases {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &nonos].concat(), MIN_FREE, true);
        alone(&mut mac, &r);
        assert!(matches!(adopt(&mut mac, REC), Err(Stop::Refused(Refusal::NotOurs(_)))), "{r:?}");
        assert!(!mac.files.contains_key(ROOT_RECORD), "{r:?}");
        assert!(!mac.ran.iter().any(|c| c.contains("delete")));
    }
}

#[cfg(feature = "partition")]
#[test]
fn partitions_are_adopted_only_as_macos_store_and_its_nonos_areas() {
    use crate::flow_partition::partition;
    let mut mac = Recorded::m5();
    let before = mac.parts.clone();
    partition(&mut mac, 0, REC, 1_796_472_000).unwrap();
    let real = crate::record::parse(&mac.files[REC]).unwrap();
    let uuid = |f: &dyn Fn(&crate::disks::Partition) -> bool| {
        mac.parts.iter().find(|p| f(p)).unwrap().uuid.clone()
    };
    let recovery = uuid(&|p| p.content == "Apple_APFS_Recovery");
    let isc = uuid(&|p| p.device == "disk0s1");
    let forged =
        [Record { boot: Some(recovery), ..real.clone() }, Record { store: Some(isc), ..real.clone() }];
    for r in forged {
        alone(&mut mac, &r);
        assert!(matches!(adopt(&mut mac, REC), Err(Stop::Refused(Refusal::NotOurs(_)))), "{r:?}");
        assert!(!mac.files.contains_key(ROOT_RECORD));
    }
    alone(&mut mac, &real);
    assert_eq!(adopt(&mut mac, REC), Ok(()));
    assert_eq!(uninstall(&mut mac, REC), Ok(()));
    assert_eq!(mac.parts, before);
}
