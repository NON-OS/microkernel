// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The start blob, byte for byte as nonos-std writes one, and refused where
//! the kernel would refuse it.

use nonos_dev::{start_blob, ARGV_MAX, WORDS_MAX};

#[test]
fn the_blob_nonos_std_writes() {
    let blob = start_blob(Some(&b"/home/nonos/hello"[..]), &[], &[b"hello", b"-v", b""]).unwrap();
    assert_eq!(blob, b"\x01nonos-start/1\0cwd=/home/nonos/hello\0\x01\0hello\0-v\0".to_vec());
}

#[test]
fn the_environment_goes_in_the_header_as_env_words() {
    let env: [&[u8]; 2] = [b"HOME=/home/nonos", b"LANG=C"];
    let blob = start_blob(Some(&b"/a"[..]), &env, &[b"hello"]).unwrap();
    let want = b"\x01nonos-start/1\0cwd=/a\0env=HOME=/home/nonos\0env=LANG=C\0\x01\0hello";
    assert_eq!(blob, want.to_vec());
}

#[test]
fn a_nul_or_too_much_is_refused() {
    assert_eq!(start_blob(Some(&b"/a"[..]), &[], &[b"x\0y"]), None);
    assert_eq!(start_blob(Some(&b"/a\0"[..]), &[], &[b"x"]), None);
    assert_eq!(start_blob(Some(&b"/a"[..]), &[b"A=x\0y"], &[b"x"]), None, "a NUL in a value");
    let long = vec![b'a'; ARGV_MAX];
    assert_eq!(start_blob(Some(&b"/a"[..]), &[], &[&long]), None);
    let value = [&b"A="[..], &long[..ARGV_MAX - 24]].concat();
    // The header is 24 bytes, and 47 more stay free for the hwcap words the
    // kernel puts beside it (src/process/core/start_header.rs HWCAP_WORDS).
    let fit = ARGV_MAX - 24 - 47;
    assert!(start_blob(Some(&b"/a"[..]), &[], &[&long[..fit]]).is_some(), "fits to the byte");
    assert_eq!(start_blob(Some(&b"/a"[..]), &[], &[&long[..=fit]]), None, "the hwcap room");
    assert_eq!(start_blob(None, &[], &[&long]).map(|b| b.len()), Some(ARGV_MAX), "no header");
    assert_eq!(start_blob(Some(&b"/a"[..]), &[&value], &[b"x"]), None, "the environment counts");
}

#[test]
fn with_no_cwd_the_header_holds_the_environment_alone() {
    let blob = start_blob(None, &[b"HOME=/home/nonos"], &[b"sd", b"-v"]).unwrap();
    assert_eq!(blob, b"\x01nonos-start/1\0env=HOME=/home/nonos\0\x01\0sd\0-v".to_vec());
    let bare = start_blob(None, &[], &[b"sd", b"-v", b""]).unwrap();
    assert_eq!(bare, b"sd\0-v\0".to_vec(), "given nothing, no header");
}

#[test]
fn words_past_the_kernel_bound_are_refused() {
    let one: &[u8] = b"a";
    let args = vec![one; WORDS_MAX];
    assert!(start_blob(None, &[], &args).is_some(), "no header: every word");
    assert_eq!(start_blob(None, &[], &vec![one; WORDS_MAX + 1]), None);
    // The magic, cwd and end words, and two free for the hwcap words.
    let fit = vec![one; WORDS_MAX - 5];
    assert!(start_blob(Some(&b"/a"[..]), &[], &fit).is_some(), "fits to the word");
    assert_eq!(start_blob(Some(&b"/a"[..]), &[], &vec![one; WORDS_MAX - 4]), None);
}
