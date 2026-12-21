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

use nonos_dev::{start_blob, ARGV_MAX};

#[test]
fn the_blob_nonos_std_writes() {
    let blob = start_blob(b"/home/nonos/hello", &[], &[b"hello", b"-v", b""]).unwrap();
    assert_eq!(blob, b"\x01nonos-start/1\0cwd=/home/nonos/hello\0\x01\0hello\0-v\0".to_vec());
}

#[test]
fn the_environment_goes_in_the_header_as_env_words() {
    let env: [&[u8]; 2] = [b"HOME=/home/nonos", b"LANG=C"];
    let blob = start_blob(b"/a", &env, &[b"hello"]).unwrap();
    let want = b"\x01nonos-start/1\0cwd=/a\0env=HOME=/home/nonos\0env=LANG=C\0\x01\0hello";
    assert_eq!(blob, want.to_vec());
}

#[test]
fn a_nul_or_too_much_is_refused() {
    assert_eq!(start_blob(b"/a", &[], &[b"x\0y"]), None);
    assert_eq!(start_blob(b"/a\0", &[], &[b"x"]), None);
    assert_eq!(start_blob(b"/a", &[b"A=x\0y"], &[b"x"]), None, "a NUL in a value");
    let long = vec![b'a'; ARGV_MAX];
    assert_eq!(start_blob(b"/a", &[], &[&long]), None);
    let value = [&b"A="[..], &long[..ARGV_MAX - 24]].concat();
    assert!(start_blob(b"/a", &[], &[&long[..ARGV_MAX - 24]]).is_some(), "fits to the byte");
    assert_eq!(start_blob(b"/a", &[&value], &[b"x"]), None, "the environment counts");
}
