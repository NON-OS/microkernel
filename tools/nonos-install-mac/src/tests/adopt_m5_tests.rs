// NONOS Operating System (AGPL-3.0-or-later)
//! Adoption on the recorded M5 of the owner: never the decoy or the user volume,
//! even renamed NONOS, unless root copy names that very volume; never a
//! person copy that drops the copy of a line root has while what it names is
//! still there; and never a store size below what the store holds.

use super::fixture::*;
use super::flow_tests::REC;
use crate::adopt::adopt;
use crate::flow::Stop;
use crate::guard::Refusal;
#[cfg(feature = "partition")]
use crate::record::parse;
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;

const DECOY: &str = "disk3s7";
const USER: &str = "disk3s8";

fn refused(mac: &mut Recorded) -> bool {
    let r = adopt(mac, REC);
    matches!(r, Err(Stop::Refused(Refusal::NotOurs(_))))
}

#[test]
fn the_decoy_or_a_user_volume_renamed_nonos_is_never_adopted() {
    for dev in [DECOY, USER] {
        let mut mac = Recorded::m5();
        mac.put_record(REC, render(&Record { volume: Some(uuid_of(dev)), ..Default::default() }));
        mac.files.remove(ROOT_RECORD);
        assert!(refused(&mut mac), "{dev}");
        // Renamed NONOS, with no group: those of still not the installer.
        let at = mac.vols.iter().position(|v| v.0 == dev).unwrap();
        mac.vols[at].1 = "NONOS";
        assert!(refused(&mut mac), "{dev} renamed");
        assert!(!mac.files.contains_key(ROOT_RECORD));
    }
    // Unless root copy names that very volume: then it is that of the installer.
    let mut mac = Recorded::m5();
    let at = mac.vols.iter().position(|v| v.0 == USER).unwrap();
    mac.vols[at].1 = "NONOS";
    let r = Record { volume: Some(uuid_of(USER)), ..Default::default() };
    mac.put_record(REC, render(&r));
    mac.files.insert(ROOT_RECORD.into(), b"volume 00000000-0000-4000-8000-0000000000aa\n".to_vec());
    assert!(refused(&mut mac), "root names another volume");
    mac.files.insert(ROOT_RECORD.into(), render(&r).into_bytes());
    assert_eq!(adopt(&mut mac, REC), Ok(()));
}

#[cfg(feature = "partition")]
#[test]
fn a_copy_that_drops_roots_partition_lines_is_never_adopted() {
    use crate::flow_partition::partition;
    let mut mac = Recorded::m5();
    partition(&mut mac, 0, REC, 1_796_472_000).unwrap();
    let root = parse(&mac.files[ROOT_RECORD]).unwrap();
    for user in [
        Record { store: None, store_size: None, boot: None, ..root.clone() },
        Record { boot: None, ..root.clone() },
        Record { store_size: None, ..root.clone() },
        Record { store_size: Some(1), ..root.clone() },
    ] {
        mac.files.insert(REC.into(), render(&user).into_bytes());
        assert!(refused(&mut mac), "{user:?}");
        assert_eq!(parse(&mac.files[ROOT_RECORD]), Some(root.clone()), "root's copy kept");
    }
}

/// Root copy names a store and size, the person has neither, and the
/// boot area is gone but the store of macOS is still short of its size: refused.
#[cfg(feature = "partition")]
#[test]
fn without_a_store_line_macos_must_be_back_to_its_size() {
    use crate::flow_partition::partition;
    let mut mac = Recorded::m5();
    partition(&mut mac, 0, REC, 1_796_472_000).unwrap();
    let root = parse(&mac.files[ROOT_RECORD]).unwrap();
    mac.parts.retain(|p| p.content != crate::disks::BOOT_TYPE);
    let store = Record { store: None, store_size: None, boot: None, ..root.clone() };
    mac.files.insert(REC.into(), render(&store).into_bytes());
    mac.files.insert(ROOT_RECORD.into(), render(&Record { store: None, ..root }).into_bytes());
    assert!(refused(&mut mac));
}

/// With no root copy to compare, a recorded store size below what macOS
/// store holds now cannot be the size it had before the shrink: refused.
#[cfg(feature = "partition")]
#[test]
fn a_store_size_below_the_live_store_is_never_adopted() {
    use crate::flow_partition::partition;
    let mut mac = Recorded::m5();
    partition(&mut mac, 0, REC, 1_796_472_000).unwrap();
    let real = parse(&mac.files[REC]).unwrap();
    mac.files.remove(ROOT_RECORD);
    mac.files.insert(
        REC.into(),
        render(&Record { store_size: Some(1 << 30), ..real.clone() }).into_bytes(),
    );
    assert!(refused(&mut mac));
    mac.files.insert(REC.into(), render(&real).into_bytes());
    assert_eq!(adopt(&mut mac, REC), Ok(()));
}
