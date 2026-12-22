// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `args_into` hands a program its words without a closed leading start
//! header, so every reader of raw words (hwreport, model_fetch, the linux
//! capsule, the SDK `env::args`) sees what it saw before the Terminal gave
//! each start an environment; anything else passes byte for byte.

use super::slice::bytes::args_into;
use super::syscall::{answer, writes};

/// `args_into` over a kernel that hands back `blob`, into 128 bytes.
fn read(blob: &[u8]) -> (i64, Vec<u8>) {
    writes(vec![(0, blob.to_vec())]);
    answer(i64::try_from(blob.len()).unwrap());
    let mut buf = [0u8; 128];
    let n = args_into(&mut buf);
    writes(vec![]);
    (n, buf[..usize::try_from(n).unwrap().min(128)].to_vec())
}

#[test]
fn a_closed_header_is_skipped_and_the_words_after_it_kept() {
    let env = b"\x01nonos-start/1\0env=HOME=/home/nonos\0\x01\0hwreport\0--print";
    assert_eq!(read(env), (16, b"hwreport\0--print".to_vec()));
    let hwcap = b"\x01nonos-start/1\0hwcap=1f\0hwcap2=0\0cwd=/a\0\x01\0sd";
    assert_eq!(read(hwcap), (2, b"sd".to_vec()), "the words the kernel adds are header words");
    assert_eq!(read(b"\x01nonos-start/1\0env=A=1\0\x01").0, 0, "a header and no word");
}

#[test]
fn without_a_closed_header_the_words_pass_as_they_are() {
    for blob in [
        &b"hwreport\0--print"[..],
        b"\x01nonos-start/1\0env=A=1\0sd",
        b"sd\0\x01nonos-start/1\0\x01",
        b"\x01nonos-start/10\0\x01\0sd",
        b"",
    ] {
        assert_eq!(read(blob), (i64::try_from(blob.len()).unwrap(), blob.to_vec()));
    }
}

#[test]
fn a_buffer_too_short_is_told_the_length_with_the_header() {
    answer(40);
    assert_eq!(args_into(&mut [0u8; 8]), 40);
    assert_eq!(args_into(&mut []), 40);
}
