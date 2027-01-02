// NONOS Operating System (AGPL-3.0-or-later)
//! What the installer refuses before it asks the Mac anything: the group of
//! macOS as its own, a record it never wrote, a word with more than a word in
//! it, and keys that are not the ones it holds.

use super::fixture::{uuid_of, DEFAULT_GROUP, NONOS_GROUP};
use super::verify_tests::{object, test_keys};
use crate::apfs::Info;
use crate::guard::{nonos_group, Refusal};
use crate::record::{parse, Record};
use crate::recovery::{script, Target};
use crate::verify::{check, sha256_hex, Keys, Refused};

/// The group taken for a volume `name` in `group`.
fn of(name: &str, group: Option<&str>) -> Result<String, Refusal> {
    nonos_group(DEFAULT_GROUP, &volume(name, group))
}

fn volume(name: &str, group: Option<&str>) -> Info {
    Info {
        device: "disk3s7".into(),
        name: name.into(),
        container: "disk3".into(),
        group: group.map(str::to_owned),
        filevault: true,
        mount: None,
        uuid: None,
        internal: true,
    }
}

#[test]
fn the_group_of_macos_or_of_another_volume_is_never_taken_for_nonos() {
    assert_eq!(of("NONOS - Data", Some(NONOS_GROUP)), Ok(NONOS_GROUP.to_owned()));
    assert_eq!(of("Projects", Some(NONOS_GROUP)), Err(Refusal::NotThere));
    assert_eq!(of("NONOS - Data", None), Err(Refusal::NoGroupYet));
    for group in [DEFAULT_GROUP.to_owned(), DEFAULT_GROUP.to_lowercase()] {
        let refused = Err(Refusal::DefaultGroup(group.clone()));
        assert_eq!(of("NONOS - Data", Some(&group)), refused);
    }
}

#[test]
fn a_record_says_each_thing_once_and_as_the_installer_writes_it() {
    let (a, b) = (uuid_of("disk3s7"), uuid_of("disk3s8"));
    let volume = Record { volume: Some(a.clone()), ..Default::default() };
    assert_eq!(parse(format!("volume {a}\n").as_bytes()), Some(volume));
    let size = Record { store_size: Some(5), ..Default::default() };
    assert_eq!(parse(b"store-size 5\n"), Some(size));
    for bad in [
        format!("volume {a}\nvolume {b}\n"),
        "store-size 5\nstore-size 5\n".to_owned(),
        "store-size +5\n".to_owned(),
        "store-size \n".to_owned(),
        "volume disk3s7\n".to_owned(),
    ] {
        assert_eq!(parse(bad.as_bytes()), None, "{bad}");
    }
}

#[test]
fn a_digest_or_folder_that_is_more_than_a_word_makes_no_script() {
    let (system, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let hex = "0123456789abcdef".repeat(4);
    let made = |sha256: &str, dir: &str| {
        let (system, data) = (system.as_str(), data.as_str());
        let t = Target { group: NONOS_GROUP, system, data, sha256, dir, macho: false };
        script(&t, "test").is_some()
    };
    assert!(made(&hex, "nonos-install"));
    assert!(!made(&format!("{}\"", &hex[..63]), "nonos-install"));
    for dir in ["", "a b", "$(reboot)", "../x"] {
        assert!(!made(&hex, dir), "{dir}");
    }
}

#[test]
fn a_bundle_that_names_another_second_key_is_refused_as_such() {
    let (k, other) = (test_keys(6), test_keys(7));
    let o = object();
    let keys = Keys { mldsa65: &other.pq_pub, ..k.keys() };
    assert_eq!(check(&o, &sha256_hex(&o), &k.sign(&o), &keys), Err(Refused::Bundle));
}

#[test]
fn a_first_key_that_is_no_key_admits_nothing() {
    let k = test_keys(8);
    let o = object();
    let no_key = (0..=u8::MAX)
        .map(|n| [n; 32])
        .find(|b| ed25519_dalek::VerifyingKey::from_bytes(b).is_err())
        .unwrap();
    let keys = Keys { ed25519: &no_key, ..k.keys() };
    let refused = Err(Refused::Signature { ed25519: false, mldsa65: true });
    assert_eq!(check(&o, &sha256_hex(&o), &k.sign(&o), &keys), refused);
}
