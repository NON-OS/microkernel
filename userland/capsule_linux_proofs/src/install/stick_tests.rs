//! The install medium of catalogue contents (stick.rs): a content on it that
//! is the one the market pins installs with no network, bytes that are not
//! it fall through to the network and are never taken, and a Debian closure
//! the medium holds whole needs no mirror.

use std::cell::RefCell;

use super::stick::{content, medium_name, needs_mirror, package, From, ORDER};

fn pin_of(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

/// The content of `pin` from sources each giving `given(source)`, and the sources asked.
fn take(
    pin: &[u8; 32],
    given: impl Fn(From) -> Option<Vec<u8>>,
) -> (Option<(Vec<u8>, From)>, Vec<From>) {
    let asked = RefCell::new(Vec::new());
    let got = content(pin, |s| {
        asked.borrow_mut().push(s);
        given(s)
    });
    (got, asked.into_inner())
}

#[test]
fn the_medium_is_asked_before_the_network() {
    assert_eq!(ORDER, [From::Medium, From::Network]);
}

#[test]
fn a_content_on_the_medium_installs_with_no_network() {
    let body = b"the content of a recipe".to_vec();
    let (got, asked) = take(&pin_of(&body), |s| (s == From::Medium).then(|| body.clone()));
    assert_eq!(got, Some((body, From::Medium)));
    assert_eq!(asked, [From::Medium], "the network is never asked");
}

#[test]
fn bytes_on_the_medium_that_are_not_the_pin_fall_through_to_the_network() {
    let body = b"the content of a recipe".to_vec();
    let (got, asked) = take(&pin_of(&body), |s| match s {
        From::Medium => Some(b"the content of another".to_vec()),
        From::Network => Some(body.clone()),
    });
    assert_eq!(got, Some((body, From::Network)));
    assert_eq!(asked, [From::Medium, From::Network]);
}

#[test]
fn no_source_holding_the_pin_installs_nothing() {
    let pin = pin_of(b"wanted");
    assert_eq!(take(&pin, |_| Some(b"other".to_vec())).0, None);
    assert_eq!(take(&pin, |_| None).0, None);
}

#[test]
fn a_package_on_the_medium_is_taken_only_with_its_pinned_sha256() {
    let sha = |b: &[u8]| *blake3::hash(b).as_bytes();
    let deb = b"a .deb".to_vec();
    assert_eq!(package(&sha(&deb), Some(deb.clone()), sha), Some(deb.clone()));
    assert_eq!(package(&sha(b"another"), Some(deb.clone()), sha), None);
    assert_eq!(package(&sha(&deb), None, sha), None);
}

#[test]
fn a_closure_the_medium_holds_whole_needs_no_mirror() {
    assert!(!needs_mirror([true, true, true].into_iter()));
    assert!(needs_mirror([true, false, true].into_iter()));
    assert!(!needs_mirror(core::iter::empty()), "no package pinned asks no mirror");
}

#[test]
fn a_pool_file_has_its_last_part_as_its_name_on_the_medium() {
    assert_eq!(
        medium_name("pool/main/g/glibc/libc6_2.43-4_amd64.deb"),
        Some("libc6_2.43-4_amd64.deb")
    );
    assert_eq!(medium_name("libc6.deb"), Some("libc6.deb"));
    for bad in ["pool/main/", "pool/..", "pool/.", "", "pool/a\0b"] {
        assert_eq!(medium_name(bad), None, "{bad:?}");
    }
}
