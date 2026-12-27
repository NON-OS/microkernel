// NONOS Operating System (AGPL-3.0-or-later)
//! Which image the installer takes for this Mac from the lists of macOS, and
//! the IM4P it opens: the form macOS has it in, and no other.

use crate::firmware_made::*;
use crate::installer_firmware::build_manifest::{system_version as version_of, trackpad_image};
use crate::installer_firmware::im4p::parse;
use crate::installer_firmware::plist::Plist;

/// The path and build named by these identities, or why not.
fn named(identities: &[String]) -> Result<(String, String), &'static str> {
    let text = build_manifest(identities);
    let list = Plist::parse(&text).unwrap();
    trackpad_image(&list).map(|n| (n.path.to_owned(), n.build.to_owned()))
}

fn ours(path: &str, flags: &str) -> String {
    identity("j813ap", "0x8142", "25G72", Some((path, flags)))
}

#[test]
fn the_image_is_that_of_this_machine() {
    let other = Some(("Firmware/J815_Multitouch.im4p", FIRMWARE));
    let all = [
        identity("j815ap", "0x8142", "25G72", other),
        identity("j813ap", "0x8132", "25G72", other),
        identity("j813ap", "0x8142", "25G72", None),
        ours(IMAGE, FIRMWARE),
        ours(IMAGE, FIRMWARE),
    ];
    assert_eq!(named(&all), Ok((IMAGE.into(), "25G72".into())));
    assert!(named(&all[..3]).is_err() && named(&[]).is_err());
}

#[test]
fn two_images_or_builds_for_this_machine_are_refused() {
    let one = ours(IMAGE, FIRMWARE);
    assert!(named(&[one.clone(), ours("Firmware/Other.im4p", FIRMWARE)]).is_err());
    let build = identity("j813ap", "0x8142", "25G73", Some((IMAGE, FIRMWARE)));
    assert!(named(&[one, build]).is_err());
}

#[test]
fn only_firmware_macos_itself_sends_is_taken() {
    let not = |key: &str| format!("{FIRMWARE}<key>{key}</key><false/>");
    let is = |key: &str| format!("{FIRMWARE}<key>{key}</key><true/>");
    for key in ["IsLoadedByiBoot", "IsLoadedByiBootStage1"] {
        assert!(named(&[ours(IMAGE, &not(key))]).is_ok(), "{key}");
        assert!(named(&[ours(IMAGE, &is(key))]).is_err(), "{key}");
    }
    assert!(named(&[ours(IMAGE, "")]).is_err());
    assert!(named(&[ours(IMAGE, "<key>IsFUDFirmware</key><false/>")]).is_err());
}

#[test]
fn a_path_that_does_not_lead_down_is_refused() {
    let long = format!("{}.im4p", "a".repeat(508));
    for bad in [
        "/a.im4p",
        "../a.im4p",
        "a/../b.im4p",
        "./a.im4p",
        "a//b.im4p",
        "a b.im4p",
        "a.img4",
        &long,
    ] {
        assert!(named(&[ours(bad, FIRMWARE)]).is_err(), "{bad}");
    }
}

#[test]
fn the_version_is_both_words_or_none() {
    let text = system_version("26.6", "25G72");
    assert_eq!(version_of(&Plist::parse(&text).unwrap()), Ok(("26.6", "25G72")));
    let half = text.replace("ProductVersion", "Other");
    assert!(version_of(&Plist::parse(&half).unwrap()).is_err());
}

#[test]
fn an_image_is_read_as_it_is() {
    let long = vec![7; 70_000];
    for b in [&b"x"[..], &long[..127], &long[..128], &long[..256], &long] {
        assert_eq!(parse(&im4p("mtfw", b, &[])), Ok(b));
    }
}

#[test]
fn another_form_of_image_is_refused() {
    let packed = element(0x30, &[element(2, &[1]), element(2, &[9])].concat());
    let tails: [(&str, Vec<u8>); 3] = [
        ("packed bytes", packed.clone()),
        ("keys", element(4, b"keys")),
        ("a context part", element(0xa0, &packed)),
    ];
    for (what, tail) in tails {
        assert!(parse(&im4p("mtfw", b"x", &tail)).is_err(), "{what}");
    }
    let whole = im4p("mtfw", &[7; 300], &[]);
    assert!(parse(&im4p("rkrn", b"x", &[])).is_err(), "another type");
    assert!(parse(&[whole.clone(), vec![0]].concat()).is_err(), "bytes after");
    assert!((0..whole.len()).all(|n| parse(&whole[..n]).is_err()), "cut short anywhere");
    let mut magic = im4p("mtfw", b"x", &[]);
    magic[4] ^= 1;
    assert!(parse(&magic).is_err(), "another magic");
}

#[test]
fn a_length_not_in_its_fewest_bytes_is_refused() {
    let inner = im4p("mtfw", b"x", &[])[2..].to_vec();
    let n = inner.len() as u8;
    let with = |head: &[u8]| parse(&[head, &inner].concat()).is_ok();
    assert!(with(&[0x30, n]));
    assert!(!with(&[0x30, 0x81, n]) && !with(&[0x30, 0x82, 0, n]) && !with(&[0x30, 0x80]));
    assert!(!with(&[0x30, 0x85, 0, 0, 0, 0, n]) && !with(&[0x31, n]));
}
