// NONOS Operating System (AGPL-3.0-or-later)
//! A TLS session net.nym opens, to its directory or to a gateway, carries
//! nothing unless the chain verified for the name at the time of the clock;
//! nonos_tls refuses an expired, wrong-name or self-signed chain
//! (tls_proofs). A refused session said only a stage number on the log, and
//! a refused gateway nothing at all. Each now says why, in words.

use std::fs;
use std::path::Path;

use crate::directory_sync::tls_words::why;

const STAGES: [u64; 8] = [1, 2, 3, 4, 5, 6, 140, 0];

#[test]
fn a_session_that_worked_says_nothing() {
    assert_eq!(why(4, true), None, "a 4-byte body is not a refused certificate");
    assert_eq!(why(9_000, true), None);
}

#[test]
fn each_way_a_session_ends_is_said_apart() {
    let said: Vec<&[u8]> = STAGES.iter().map(|&s| why(s, false).expect("words")).collect();
    for (i, a) in said.iter().enumerate() {
        for b in &said[i + 1..] {
            assert_ne!(a, b, "two endings read alike");
        }
        let text = core::str::from_utf8(a).expect("utf-8");
        assert!(text.chars().all(|c| c.is_ascii_graphic() || c == ' '), "{text}");
        assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}: a number, not words");
    }
}

#[test]
fn a_refused_certificate_names_each_reason_it_can_have() {
    let text = core::str::from_utf8(why(4, false).expect("words")).expect("utf-8");
    for reason in ["expired", "not yet valid", "another name", "issuer"] {
        assert!(text.contains(reason), "{text}: {reason}");
    }
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_nym/src");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn the_directory_and_the_gateway_both_say_why() {
    let fetch = source("directory_sync/fetch_at.rs");
    assert!(fetch.contains("tls_words::why(stage, raw.is_ok())"));
    assert!(fetch.contains("say_text(b\"directory fetch refused:\", why)"));
    let establish = source("gateway_client/establish.rs");
    assert!(establish.contains("tls_words::why(stage, false)"));
    assert!(establish.contains("say_text(b\"gateway link refused:\", words)"));
}

/// Every Rust file under `dir`, as (path, text).
fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("source dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push((path.display().to_string(), fs::read_to_string(&path).expect("source")));
        }
    }
}

/*
 * The checked opens are the only ones: the gateway through `connect` and the
 * directory through `exchange`, each given the name and the clock. No file
 * opens a session that skips the chain.
 */
#[test]
fn every_session_net_nym_opens_checks_the_chain() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_nym/src"), &mut files);
    assert!(files.len() > 50, "the capsule sources were found");
    for (path, text) in &files {
        assert!(!text.contains("_unauthenticated"), "{path}: a session with no chain check");
    }
    let wire = source("gateway_client/wire.rs");
    assert!(wire.contains("connect(&mut Socket { tcp_port, stream }, host, rtc_now())?"));
    let fetch = source("directory_sync/fetch_at.rs");
    assert!(fetch.contains("exchange(&mut io, host, request.as_bytes(), now, max)"));
    assert!(fetch.contains("let now = rtc_now();"));
}
