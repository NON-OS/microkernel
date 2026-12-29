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

use crate::*;

#[test]
fn a_frame_reads_back_as_written_and_nothing_inexact_reads() {
    let f = pick_frame(READ, 0, &read_body(5, 9)).unwrap();
    assert_eq!(&f[..12], &[b'N', b'P', b'K', b'1', READ, 0, 0, 0, 12, 0, 0, 0]);
    let got = pick_decode(&f).unwrap();
    assert_eq!((got.op, got.status, read_of(got.body)), (READ, 0, Some((5, 9))));
    let mut long = f.clone();
    long.push(0);
    assert_eq!(pick_decode(&long), None, "a body past its len");
    assert_eq!(pick_decode(&f[..f.len() - 1]), None, "a body short of its len");
    let mut reserved = f.clone();
    reserved[6] = 1;
    assert_eq!(pick_decode(&reserved), None);
    let mut op = f.clone();
    op[4] = LAST_OP + 1;
    assert_eq!(pick_decode(&op), None);
    assert_eq!(pick_decode(b"NBX1\x04\0\0\0\0\0\0\0"), None, "the box's magic");
    assert_eq!(pick_frame(WRITE, 0, &vec![0; PICK_MAX_BODY + 1]), None);
    assert!(pick_frame(WRITE, 0, &vec![0; PICK_MAX_BODY]).is_some());
}

#[test]
fn bodies_read_only_when_exact() {
    assert_eq!(ask_open_of(&ask_open_body(7)), Some(7));
    assert_eq!(ask_open_of(&[0; 9]), None);
    let s = ask_save_body(10, "a.txt").unwrap();
    assert_eq!(ask_save_of(&s), Some((10, &b"a.txt"[..])));
    assert_eq!(ask_save_of(&s[..s.len() - 1]), None);
    assert_eq!(ask_save_body(10, "../a"), None);
    assert_eq!(state_of(&state_body(Some((3, "b.png")))), Some(Some((3, "b.png"))));
    assert_eq!(state_of(&state_body(None)), Some(None));
    let mut bad = state_body(Some((3, "b.png")));
    bad[10] = b'/';
    assert_eq!(state_of(&bad), None, "a told name is plain or not read");
    assert_eq!(read_of(&read_body(0, u32::MAX)), Some((0, CHUNK_MAX)));
    assert_eq!(write_of(&write_body(4, b"xy").unwrap()), Some((4, &b"xy"[..])));
    assert_eq!(write_body(0, &vec![0; CHUNK_MAX + 1]), None);
    assert_eq!(written_of(&written_body(8)), Some(8));
}

#[test]
fn a_name_is_one_plain_name_never_a_path() {
    for good in ["a", "photo 1.jpg", "عکس سفر.png", "🎉 party.txt", "x".repeat(NAME_MAX).as_str()]
    {
        assert_eq!(plain_name(good.as_bytes()), Some(good), "{good:?}");
    }
    let long = "x".repeat(NAME_MAX + 1);
    for bad in [
        "",
        ".",
        "..",
        "../etc/passwd",
        "a/b",
        "/root/x",
        "a\\b",
        ".hidden",
        "a\nb",
        "a\0b",
        "a\u{7f}",
        "evil\u{202e}gpj.exe",
        "a\u{2066}b",
        long.as_str(),
    ] {
        assert_eq!(plain_name(bad.as_bytes()), None, "{bad:?}");
    }
    assert_eq!(plain_name(&[0xff, 0x41]), None, "not UTF-8");
    assert_eq!(leaf("/root/home/notes.txt"), Some("notes.txt"));
    assert_eq!(leaf("/root/home/"), None);
}
