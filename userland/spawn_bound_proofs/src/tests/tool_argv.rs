// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words a tool start hands its tool: a blob whose first word that
//! reaches the tool is in the form of a start header is refused, a leading
//! empty word included; every other blob is split as before.

use crate::tool_argv::{tool_words, StartHeader, START_MARK};

const HEADER: &[u8] = b"\x01nonos-start/1\0cwd=/x\0env=K=V\0\x01\0cc-test";

fn words(blob: &[u8]) -> Vec<String> {
    tool_words(blob).unwrap_or_else(|e| panic!("{blob:?} refused: {e:?}"))
}

#[test]
fn the_mark_is_the_first_byte_of_the_header_crt1_and_std_read() {
    assert_eq!(START_MARK, 0x01);
    let crt1 = include_str!("../../../nonos_musl/overlay/crt/crt1.c");
    assert!(crt1.contains("#define HEADER \"\\x01nonos-start/1\""));
    let std = include_str!("../../../../toolchain/nonos-std/sys/args/nonos.rs");
    assert!(std.contains("const HEADER: &[u8] = b\"\\x01nonos-start/1\";"));
    assert!(std.contains("const END: &[u8] = b\"\\x01\";"));
}

#[test]
fn a_plain_header_is_refused() {
    assert_eq!(tool_words(HEADER), Err(StartHeader));
    assert_eq!(tool_words(b"\x01nonos-start/1"), Err(StartHeader));
    assert_eq!(tool_words(b"\x01"), Err(StartHeader), "the end word alone");
    assert_eq!(tool_words(b"\x01nonos-start/2\0a"), Err(StartHeader), "any version");
}

#[test]
fn a_header_after_empty_words_is_refused() {
    let one = [b"\0".as_slice(), HEADER].concat();
    assert_eq!(tool_words(&one), Err(StartHeader), "one empty word first");
    let two = [b"\0\0".as_slice(), HEADER].concat();
    assert_eq!(tool_words(&two), Err(StartHeader), "two empty words first");
    assert_eq!(tool_words(b"\0\0\x01"), Err(StartHeader));
}

#[test]
fn a_normal_argument_vector_is_admitted() {
    assert_eq!(words(b"cc-test\0-c\0a.c"), ["cc-test", "-c", "a.c"]);
    assert_eq!(words(b"\0cc-test\0\0x\0"), ["cc-test", "x"], "empty words still dropped");
    let later = words(b"cc-test\0\x01nonos-start/1");
    assert_eq!(later, ["cc-test", "\x01nonos-start/1"], "a later word is an argument");
    assert_eq!(words(b"a\xffb"), ["a\u{fffd}b"], "a bad byte is replaced as before");
}

#[test]
fn an_empty_blob_gives_no_words_as_before() {
    for blob in [b"".as_slice(), b"\0", b"\0\0\0"] {
        assert!(words(blob).is_empty(), "{blob:?}");
    }
}
