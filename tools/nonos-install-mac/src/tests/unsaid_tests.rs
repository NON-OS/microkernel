// NONOS Operating System (AGPL-3.0-or-later)
//! What diskutil leaves out is never taken as a yes: a disk it does not call
//! internal is not, and a volume it says nothing of is not encrypted, locked
//! or converting, and is told apart from one it calls unlocked.

use plist::{Dictionary, Value};

use crate::apfs::{containers, info, Info, Volume};

fn bytes(d: Dictionary) -> Vec<u8> {
    let mut out = Vec::new();
    Value::Dictionary(d).to_writer_xml(&mut out).unwrap();
    out
}

fn dict(text: &[(&str, &str)], flags: &[(&str, bool)]) -> Dictionary {
    let text = text.iter().map(|(k, v)| (k.to_string(), Value::from(*v)));
    text.chain(flags.iter().map(|(k, v)| (k.to_string(), Value::from(*v)))).collect()
}

fn root(flags: &[(&str, bool)]) -> Info {
    let text = [
        ("DeviceIdentifier", "disk3s1s1"),
        ("VolumeName", "Macintosh HD"),
        ("APFSContainerReference", "disk3"),
    ];
    info(&bytes(dict(&text, flags))).unwrap()
}

fn volume(flags: &[(&str, bool)]) -> Volume {
    let text = [("DeviceIdentifier", "disk3s5"), ("Name", "Data"), ("APFSVolumeUUID", "A")];
    let mut c =
        dict(&[("ContainerReference", "disk3"), ("APFSContainerUUID", "B")], Default::default());
    c.insert("CapacityCeiling".into(), 10u64.into());
    c.insert("CapacityFree".into(), 5u64.into());
    c.insert("Volumes".into(), Value::Array(vec![dict(&text, flags).into()]));
    let mut top = Dictionary::new();
    top.insert("Containers".into(), Value::Array(vec![c.into()]));
    containers(&bytes(top)).unwrap().remove(0).volumes.remove(0)
}

#[test]
fn a_disk_is_internal_only_when_diskutil_says_so() {
    const IN: &str = "Internal";
    const OUT: &str = "RemovableMediaOrExternalDevice";
    assert!(root(&[(IN, true)]).internal);
    assert!(root(&[(IN, true), (OUT, false)]).internal);
    for no in [&[][..], &[(OUT, false)], &[(IN, false)], &[(IN, false), (OUT, false)]] {
        assert!(!root(no).internal, "{no:?}");
    }
    assert!(!root(&[(IN, true), (OUT, true)]).internal);
}

#[test]
fn a_volume_nothing_is_said_of_is_not_called_unlocked() {
    let v = volume(&[]);
    assert_eq!((v.filevault, v.locked, v.converting, v.crypto_said), (false, false, false, false));
    let v = volume(&[("Locked", false), ("CryptoMigrationOn", false), ("FileVault", true)]);
    assert_eq!((v.filevault, v.locked, v.converting, v.crypto_said), (true, false, false, true));
    for one in ["Locked", "CryptoMigrationOn"] {
        assert!(!volume(&[(one, false)]).crypto_said, "{one} alone");
    }
    assert!(!root(&[]).filevault);
}
