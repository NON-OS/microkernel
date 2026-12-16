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

//! Records of the old getdents (struct linux_dirent): the name and its
//! terminator after an 18-byte header, the type in the last byte, and
//! d_reclen a multiple of eight that a libc can walk by.

use alloc::vec::Vec;

use crate::dirent_old::{encode_old, record_len_old, HEADER_OLD};

const DT_DIR: u8 = 4;

#[test]
fn a_record_is_eight_byte_aligned_and_holds_name_terminator_and_type() {
    for name in ["a", "ab", "abcde", "abcdef", "a-much-longer-name"] {
        let want = HEADER_OLD + name.len() + 2;
        let got = record_len_old(name.as_bytes());
        assert!(got >= want && got.is_multiple_of(8) && got - want < 8, "{name}: {got}");
    }
}

#[test]
fn each_field_sits_where_linux_puts_it() {
    let mut out: Vec<u8> = Vec::new();
    encode_old(&mut out, b"usr", 4, DT_DIR);
    let len = record_len_old(b"usr");
    assert_eq!(out.len(), len);
    assert_eq!(u64::from_le_bytes(out[..8].try_into().unwrap()), 5, "d_ino");
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), 5, "d_off");
    assert_eq!(u16::from_le_bytes(out[16..18].try_into().unwrap()) as usize, len, "d_reclen");
    assert_eq!(&out[18..22], b"usr\0", "the name and its terminator");
    assert_eq!(out[len - 1], DT_DIR, "d_type is the last byte of the record");
}

#[test]
fn walking_by_reclen_reaches_every_name() {
    let names = ["bin", "lib", "a-much-longer-name", "x"];
    let mut out: Vec<u8> = Vec::new();
    for (i, name) in names.iter().enumerate() {
        encode_old(&mut out, name.as_bytes(), i as u64, 0);
    }
    let mut at = 0;
    for name in names {
        let reclen = u16::from_le_bytes(out[at + 16..at + 18].try_into().unwrap()) as usize;
        let end = at + 18 + out[at + 18..].iter().position(|b| *b == 0).unwrap();
        assert_eq!(&out[at + 18..end], name.as_bytes());
        at += reclen;
    }
    assert_eq!(at, out.len());
}
