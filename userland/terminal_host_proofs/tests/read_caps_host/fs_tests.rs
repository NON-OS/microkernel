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

//! slurp, and cat through it, at 256 KiB: a file of it read whole, one byte more refused.

use super::cat::cat;
use super::read_file::slurp;
use crate::clients::vfs;
use crate::fixtures::{lines, said, sized, state};

const MAX: usize = 256 * 1024;
const REFUSED: &[u8] = b"cat: f: File too large, more than 256 KiB";

#[test]
fn slurp_reads_a_file_of_256_kib_whole() {
    vfs::put(b"/home/nonos/f", sized(MAX));
    let mut st = state();
    assert_eq!(slurp(&mut st, b"cat", b"f"), Some(sized(MAX)));
    assert!(st.scrollback.rows.is_empty());
}

#[test]
fn slurp_refuses_a_file_one_byte_past_256_kib() {
    vfs::put(b"/home/nonos/f", sized(MAX + 1));
    let mut st = state();
    assert_eq!(slurp(&mut st, b"cat", b"f"), None);
    assert_eq!(st.scrollback.rows, said(false, REFUSED));
}

#[test]
fn cat_prints_a_file_of_256_kib_whole() {
    vfs::put(b"/home/nonos/f", sized(MAX));
    let mut st = state();
    cat(&mut st, &[b"cat", b"f"]);
    assert_eq!(st.scrollback.rows, lines(&sized(MAX)));
}

#[test]
fn cat_refuses_a_file_one_byte_past_256_kib_and_prints_none_of_it() {
    vfs::put(b"/home/nonos/f", sized(MAX + 1));
    vfs::put(b"/home/nonos/g", b"next".to_vec());
    let mut st = state();
    cat(&mut st, &[b"cat", b"f", b"g"]);
    let mut want = said(false, REFUSED);
    want.push((false, b"next".to_vec()));
    assert_eq!(st.scrollback.rows, want);
}

#[test]
fn cat_of_a_file_that_is_not_there_says_so_in_plain_words() {
    vfs::put(b"/home/nonos/g", b"next".to_vec());
    let mut st = state();
    cat(&mut st, &[b"cat", b"nowhere", b"g"]);
    let mut want = said(false, b"cat: nowhere: No such file or directory");
    want.push((false, b"next".to_vec()));
    assert_eq!(st.scrollback.rows, want);
}

#[test]
fn cat_of_a_file_vfs_refuses_says_why_and_no_number() {
    vfs::put(b"/home/nonos/locked", b"secret".to_vec());
    vfs::refuse(b"/home/nonos/locked", -13);
    vfs::refuse(b"/home/nonos/docs", -21);
    vfs::refuse(b"/home/nonos/odd", -77);
    let mut st = state();
    cat(&mut st, &[b"cat", b"locked", b"docs", b"odd"]);
    let rows: Vec<&[u8]> = st.scrollback.rows.iter().map(|r| r.1.as_slice()).collect();
    assert_eq!(
        rows,
        [
            &b"cat: locked: Permission denied"[..],
            b"cat: docs: Is a directory",
            b"cat: odd: Input/output error",
        ]
    );
}

#[test]
fn a_path_too_long_for_vfs_is_said_as_too_long() {
    let long = vec![b'a'; 300];
    let mut st = state();
    assert_eq!(slurp(&mut st, b"head", &long), None);
    let mut want = b"head: ".to_vec();
    want.extend_from_slice(&long);
    want.extend_from_slice(b": File name too long");
    assert_eq!(st.scrollback.rows, said(false, &want));
}

#[test]
fn a_read_that_failed_after_the_open_is_said_as_an_input_output_error() {
    vfs::put(b"/home/nonos/worn", b"w".to_vec());
    vfs::fail_read(b"/home/nonos/worn", -5);
    vfs::put(b"/home/nonos/cut", b"c".to_vec());
    vfs::fail_read(b"/home/nonos/cut", -13);
    let mut st = state();
    cat(&mut st, &[b"cat", b"worn", b"cut"]);
    let rows: Vec<&[u8]> = st.scrollback.rows.iter().map(|r| r.1.as_slice()).collect();
    assert_eq!(rows, [&b"cat: worn: Input/output error"[..], b"cat: cut: Input/output error"]);
}
