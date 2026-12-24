// NONOS Operating System (AGPL-3.0-or-later)
//! A clock that was never set, or that reads a time before this system was
//! made, cannot judge a certificate: an expired one could read as current.
//! net.nym asks before it dials, refuses such a clock in words, and never
//! hands it to the chain check.

use std::fs;
use std::path::Path;

use crate::directory_sync::clock::{refusal, FLOOR};

#[test]
fn an_unset_clock_is_refused_in_words() {
    let said = core::str::from_utf8(refusal(0).expect("refused")).expect("utf-8");
    assert_eq!(said, "the clock isn't set, so the certificate can't be checked");
}

#[test]
fn a_clock_before_this_system_was_made_is_refused() {
    // A board whose battery ran down boots in 2000; one set back by hand
    // reads a year when an old, since-expired certificate was still current.
    for now in [20000101000000, 20200615120000, FLOOR - 1] {
        let said = core::str::from_utf8(refusal(now).expect("refused")).expect("utf-8");
        assert!(said.starts_with("the clock reads a time before"), "{now}: {said}");
        assert!(said.ends_with("so the certificate can't be checked"), "{now}");
    }
}

#[test]
fn a_clock_from_the_floor_on_is_left_to_the_chain_check() {
    for now in [FLOOR, 20261224014300, 20991231235959] {
        assert_eq!(refusal(now), None, "{now}");
    }
}

/// The floor is a date in the past for any boot of this release: before the
/// time the test machine and the test gateway shim report.
#[test]
fn the_floor_is_a_time_already_past() {
    assert_eq!(FLOOR % 1_000_000, 0, "a whole day");
    const { assert!(FLOOR < 20261220000000, "the shim's time") };
    const { assert!(FLOOR > 20250101000000, "after the kernel's own floor") };
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_nym/src");
    fs::read_to_string(root.join(rel)).expect(rel)
}

fn before(text: &str, first: &str, then: &str) -> bool {
    match (text.find(first), text.find(then)) {
        (Some(a), Some(b)) => a < b,
        _ => false,
    }
}

/*
 * Both TLS links ask before a byte is dialled, and the directory judges its
 * chain against the very reading it asked about.
 */
#[test]
fn both_links_ask_the_clock_before_they_dial() {
    let fetch = source("directory_sync/fetch_at.rs");
    assert!(before(&fetch, "clock::refusal(now)", "tcp_client::connect("));
    assert!(before(&fetch, "let now = rtc_now();", "clock::refusal(now)"));
    assert_eq!(fetch.matches("rtc_now()").count(), 1, "one reading");
    assert!(fetch.contains("exchange(&mut io, host, request.as_bytes(), now, max)"));
    let establish = source("gateway_client/establish.rs");
    assert!(before(&establish, "clock::refusal(nonos_tls::rtc_now())", "wire::open("));
}
