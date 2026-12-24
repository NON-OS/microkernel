// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The start header of the environment (process/core/start_header.rs): only
//! a closed leading header is read, it fits beside the arguments, and what
//! the kernel writes reads back as what it was made from.

use crate::argv_bound::{ARGV_BYTES_MAX, ARGV_WORDS_MAX};
use crate::start_env::EnvRefused::{Malformed, TooBig};
use crate::start_env::StartEnv;

fn words(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| String::from(*p)).collect()
}

fn read(argv: &[&[u8]]) -> Result<StartEnv, crate::start_env::EnvRefused> {
    StartEnv::of_header(argv)
}

#[test]
fn only_a_closed_leading_header_is_read_and_an_open_one_is_refused() {
    assert_eq!(read(&[b"prog", b"env=1=x"]), Ok(StartEnv::default()), "no header");
    // crt1 reads every word after an open header as a header word and
    // nonos-std reads them as arguments: no start gets one.
    assert_eq!(read(&[b"\x01nonos-start/1", b"env=A=1", b"prog"]), Err(Malformed));
    assert_eq!(read(&[b"\x01nonos-start/1"]), Err(Malformed), "the magic word alone");
    assert_eq!(read(&[b"\x01nonos-start/1", b"\x01", b"env=1=x"]), Ok(StartEnv::default()));
    assert_eq!(read(&[b"\x01nonos-start/1", b"cwd=/a", b"env=1=x", b"\x01"]), Err(Malformed));
    let got = read(&[b"\x01nonos-start/1", b"cwd=/a", b"env=A=1", b"\x01", b"prog"]).expect("good");
    assert_eq!(got.start_words(Vec::new()), words(&["\u{1}nonos-start/1", "env=A=1", "\u{1}"]));
}

/// The words pass as given once the rule holds, so none in a header is
/// rewritten: a byte that is not UTF-8 refuses it, in an `env=` word or not.
#[test]
fn a_header_word_that_is_not_utf8_is_refused_not_rewritten() {
    assert_eq!(read(&[b"\x01nonos-start/1", b"env=A=\xff", b"\x01"]), Err(Malformed));
    assert_eq!(read(&[b"\x01nonos-start/1", b"cwd=/\xff", b"\x01"]), Err(Malformed));
    assert!(read(&[b"\x01nonos-start/1", b"\x01", b"arg\xff"]).is_ok(), "an argument is no header");
}

/// The fit counts the two hwcap words `set_argv` adds on aarch64, 47 bytes,
/// on every arch, both for the header of the kernel and for one a caller made.
#[test]
fn the_header_and_the_arguments_fit_the_argv_bound_with_the_hwcap_words() {
    let env = StartEnv::parse(b"A=1\0").expect("good");
    // The magic word, env=A=1, the end word, three NULs, the hwcap words.
    let header = 14 + 7 + 1 + 3 + 47;
    assert!(env.fits_beside(ARGV_BYTES_MAX - header));
    assert!(!env.fits_beside(ARGV_BYTES_MAX - header + 1));
    assert!(StartEnv::default().fits_beside(ARGV_BYTES_MAX), "none takes no room");
    assert!(!env.fits_beside(usize::MAX), "no overflow");
    let arg = vec![b'a'; ARGV_BYTES_MAX - 14 - 1 - 1 - 1 - 47];
    assert!(read(&[b"\x01nonos-start/1", b"\x01", &arg]).is_ok(), "fits to the byte");
    let arg = vec![b'a'; arg.len() + 1];
    assert_eq!(read(&[b"\x01nonos-start/1", b"\x01", &arg]), Err(TooBig));
}

/// What the kernel puts in front of a tool reads back as the same
/// environment, and so does the blob nonos-std and nonos_dev write
/// (userland/nonos_dev/tests/start.rs) once MkProcSpawn splits it.
#[test]
fn a_header_reads_back_as_the_environment_it_was_made_from() {
    let env = StartEnv::parse(b"HOME=/home/nonos\0LANG=C\0").expect("good");
    let made = env.clone().start_words(words(&["prog", "env=X=y"]));
    let made: Vec<&[u8]> = made.iter().map(|w| w.as_bytes()).collect();
    assert_eq!(read(&made), Ok(env.clone()), "an argument is no header word");
    let blob = b"\x01nonos-start/1\0cwd=/a\0env=HOME=/home/nonos\0env=LANG=C\0\x01\0hello";
    let split: Vec<&[u8]> = blob.split(|&b| b == 0).collect();
    assert_eq!(read(&split), Ok(env));
}

/// The kernel header of a tool and its words are held to the word bound
/// too, the hwcap words counted, so the tool start answers E2BIG (run.rs).
#[test]
fn a_tool_header_and_its_words_fit_the_word_bound() {
    let env = StartEnv::parse(b"A=1\0B=2\0").expect("good");
    let room = ARGV_WORDS_MAX - 2 - 2 - 2;
    let words = |n: usize| vec![String::from("a"); n];
    assert!(env.fits_with(&words(room)));
    assert!(!env.fits_with(&words(room + 1)), "one word past");
    assert!(StartEnv::default().fits_with(&words(ARGV_WORDS_MAX)), "no header, no room");
    assert!(!StartEnv::default().fits_with(&words(ARGV_WORDS_MAX + 1)));
    assert!(!env.fits_with(&[String::from("a").repeat(ARGV_BYTES_MAX)]), "the bytes still count");
}
