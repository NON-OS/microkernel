// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment rule of a start and its header (process/core/
//! start_env.rs, start_header.rs): names,
//! values, the count and byte bounds, duplicates, the errno of each refusal
//! and the exact words a header carries (the reading of one: start_header.rs).

use crate::start_env::EnvRefused::{Malformed, TooBig};
use crate::start_env::{StartEnv, ENV_BYTES_MAX, ENV_NAME_MAX, ENV_VALUE_MAX, ENV_VARS_MAX};

fn words(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| String::from(*p)).collect()
}

fn blob(entries: &[String]) -> Vec<u8> {
    entries.iter().flat_map(|e| e.bytes().chain([0])).collect()
}

/// A closed start header of `entries`, as a caller of MkProcSpawn writes
/// one, read by the kernel.
fn header(entries: &[String]) -> Result<StartEnv, crate::start_env::EnvRefused> {
    let env: Vec<String> = entries.iter().map(|e| format!("env={e}")).collect();
    let words = [&b"\x01nonos-start/1"[..]].into_iter().chain(env.iter().map(|e| e.as_bytes()));
    StartEnv::of_header(&words.chain([&b"\x01"[..]]).collect::<Vec<_>>())
}

#[test]
fn a_blob_becomes_the_exact_header_words() {
    let env = StartEnv::parse(b"HOME=/home/nonos\0EMPTY=\0").expect("a good blob");
    let got = env.start_words(words(&["tokei", "-v"]));
    let want = ["\u{1}nonos-start/1", "env=HOME=/home/nonos", "env=EMPTY=", "\u{1}", "tokei", "-v"];
    assert_eq!(got, words(&want));
    let none = StartEnv::parse(b"").expect("the empty blob is none");
    assert_eq!(none.start_words(words(&["tokei"])), words(&["tokei"]), "no header for none");
}

#[test]
fn a_name_is_a_letter_or_underscore_then_word_characters() {
    for good in ["A=1\0", "_=1\0", "_x9=1\0", "lower=1\0"] {
        assert!(StartEnv::parse(good.as_bytes()).is_ok(), "{good}");
    }
    for bad in ["=1\0", "1A=1\0", "A-B=1\0", "A B=1\0", "NOEQ\0", "A=1", "A=1\0\0", "\u{e9}=1\0"] {
        assert_eq!(StartEnv::parse(bad.as_bytes()), Err(Malformed), "{bad:?}");
    }
    let longest = format!("{}=1\0", "N".repeat(ENV_NAME_MAX));
    assert!(StartEnv::parse(longest.as_bytes()).is_ok());
    let over = format!("{}=1\0", "N".repeat(ENV_NAME_MAX + 1));
    assert_eq!(StartEnv::parse(over.as_bytes()), Err(Malformed));
}

#[test]
fn a_value_is_utf8_and_bounded() {
    assert_eq!(StartEnv::parse(b"A=\xff\0"), Err(Malformed), "a value not UTF-8");
    let longest = format!("A={}\0", "v".repeat(ENV_VALUE_MAX));
    assert!(StartEnv::parse(longest.as_bytes()).is_ok());
    let over = format!("A={}\0", "v".repeat(ENV_VALUE_MAX + 1));
    assert_eq!(StartEnv::parse(over.as_bytes()), Err(TooBig));
}

#[test]
fn the_count_and_the_bytes_are_bounded() {
    let many: Vec<String> = (0..ENV_VARS_MAX).map(|i| format!("V{i}=1")).collect();
    assert!(StartEnv::parse(&blob(&many)).is_ok(), "{ENV_VARS_MAX} variables");
    let more: Vec<String> = (0..=ENV_VARS_MAX).map(|i| format!("V{i}=1")).collect();
    assert_eq!(StartEnv::parse(&blob(&more)), Err(TooBig));
    // Values of 1019 bytes: 1024 each with the name V00 to V15, the = and the NUL.
    let full: Vec<String> =
        (0..ENV_BYTES_MAX / 1024).map(|i| format!("V{i:02}={}", "v".repeat(1019))).collect();
    assert_eq!(blob(&full).len(), ENV_BYTES_MAX);
    assert!(StartEnv::parse(&blob(&full)).is_ok());
    let mut past = full.clone();
    past[0].push('C');
    assert_eq!(StartEnv::parse(&blob(&past)), Err(TooBig));
    assert_eq!(header(&more), Err(TooBig), "a header is held to it too");
    assert!(header(&full).is_ok());
    assert_eq!(header(&past), Err(TooBig), "and to its bytes");
}

#[test]
fn a_name_given_twice_is_refused() {
    assert_eq!(StartEnv::parse(b"A=1\0A=2\0"), Err(Malformed));
    assert_eq!(StartEnv::parse(b"A=1\0B=2\0A=1\0"), Err(Malformed));
    assert!(StartEnv::parse(b"A=1\0AB=2\0B=3\0").is_ok(), "a prefix is another name");
}

#[test]
fn each_refusal_has_its_linux_errno() {
    assert_eq!(Malformed.errno(), -22, "EINVAL");
    assert_eq!(TooBig.errno(), -7, "E2BIG");
}
