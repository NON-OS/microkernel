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

//! The box wire's frames and bodies (`src/boxed`), as the window and the
//! run role both read them.

use crate::boxed::*;

fn frame(op: u8, status: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; BOX_HEADER + body.len()];
    let n = box_put(&mut out, op, status, body).unwrap();
    out.truncate(n);
    out
}

#[test]
fn a_box_frame_has_its_numbers_on_the_wire() {
    let f = frame(FILE_ROOM, 0, b"");
    assert_eq!(&f[..], &[b'N', b'B', b'X', b'1', 3, 0, 0, 0, 0, 0, 0, 0]);
    let g = frame(FILE_GET, E_NOENT, b"abc");
    assert_eq!(&g[4..12], &[2, 4, 0, 0, 3, 0, 0, 0]);
    assert_eq!(box_decode(&g), Ok(BoxFrame { op: FILE_GET, status: E_NOENT, body: b"abc" }));
    assert_eq!(
        [FILE_PUT, FILE_GET, FILE_ROOM, FILE_DROP, KEEP],
        [1, 2, 3, 4, 5],
        "the window builds against these numbers"
    );
    assert_eq!(
        [B_OK, E_NAME, E_EXIST, E_FULL, E_NOENT, E_NOHOME, E_ACCES, E_LEN, E_SEQ, E_IO, E_BUSY],
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    );
}

#[test]
fn a_box_frame_is_told_from_a_serve_one_frame_by_its_magic() {
    assert!(is_box(&frame(KEEP, 0, &[KEEP_STATE])));
    assert!(!is_box(b"NSO1\x01\x00\x00\x00\x00\x00\x00\x00"));
    assert!(!is_box(b"NBX"));
}

#[test]
fn a_box_frame_that_does_not_read_is_refused() {
    let good = frame(FILE_DROP, 0, b"\x01a");
    assert_eq!(box_decode(&good[..11]), Err(BoxRefused::Short));
    let mut magic = good.clone();
    magic[3] = b'2';
    assert_eq!(box_decode(&magic), Err(BoxRefused::Magic));
    for op in [0u8, 6, 255] {
        let mut f = good.clone();
        f[4] = op;
        assert_eq!(box_decode(&f), Err(BoxRefused::Op), "op {op}");
    }
    let mut zero = good.clone();
    zero[6] = 1;
    assert_eq!(box_decode(&zero), Err(BoxRefused::Len), "the zero field is zero");
    let mut long = good.clone();
    long.push(0);
    assert_eq!(box_decode(&long), Err(BoxRefused::Len), "a byte past len");
    assert_eq!(box_decode(&good[..good.len() - 1]), Err(BoxRefused::Len), "a byte short");
    let mut big = frame(FILE_PUT, 0, b"");
    big[8..12].copy_from_slice(&((BOX_MAX_BODY as u32) + 1).to_le_bytes());
    big.resize(BOX_HEADER + BOX_MAX_BODY + 1, 0);
    assert_eq!(box_decode(&big), Err(BoxRefused::Len), "past BOX_MAX_BODY");
    let mut out = vec![0u8; BOX_HEADER + BOX_MAX_BODY + 1];
    assert!(box_put(&mut out, FILE_PUT, 0, &vec![0u8; BOX_MAX_BODY + 1]).is_none());
    assert!(box_put(&mut out, 6, 0, b"").is_none(), "no op past KEEP is written");
    assert!(box_put(&mut [0u8; 11], FILE_ROOM, 0, b"").is_none(), "out too short");
}

#[test]
fn only_a_plain_file_name_is_taken() {
    for ok in [&b"a"[..], b"photo 1.jpg", b"x..y", &[b'n'; NAME_MAX]] {
        assert!(name_ok(ok), "{ok:?}");
    }
    let long = [b'n'; NAME_MAX + 1];
    for bad in [
        &b""[..],
        b".",
        b"..",
        b".hidden",
        b"a/b",
        b"/root",
        b"a\nb",
        b"a\x00",
        b"tab\t",
        b"del\x7f",
        &long[..],
    ] {
        assert!(!name_ok(bad), "{bad:?}");
    }
}

#[test]
fn a_put_reads_back_and_knows_its_last_chunk() {
    let p = Put { offset: 4, total: 9, name: b"note.txt", chunk: b"world" };
    let mut out = [0u8; 64];
    let n = put_body(&mut out, &p).unwrap();
    assert_eq!(n, 16 + 1 + 8 + 5);
    let back = put_of(&out[..n]).unwrap();
    assert_eq!(back, p);
    assert!(back.last());
    let first = Put { offset: 0, total: 9, name: b"note.txt", chunk: b"hell" };
    let n = put_body(&mut out, &first).unwrap();
    assert!(!put_of(&out[..n]).unwrap().last());
    let empty = Put { offset: 0, total: 0, name: b"e", chunk: b"" };
    let n = put_body(&mut out, &empty).unwrap();
    assert!(put_of(&out[..n]).unwrap().last(), "an empty file is whole at once");
}

#[test]
fn a_put_chunk_past_its_total_or_its_name_does_not_read() {
    let mut out = [0u8; 64];
    let over = Put { offset: 6, total: 9, name: b"n", chunk: b"four" };
    let n = put_body(&mut out, &over).unwrap();
    assert_eq!(put_of(&out[..n]), None, "6 + 4 is past 9");
    let wrap = Put { offset: u64::MAX, total: u64::MAX, name: b"n", chunk: b"x" };
    let n = put_body(&mut out, &wrap).unwrap();
    assert_eq!(put_of(&out[..n]), None, "an offset that wraps");
    let n = put_body(&mut out, &Put { offset: 0, total: 3, name: b"name", chunk: b"" }).unwrap();
    assert_eq!(put_of(&out[..n - 1]), None, "a name cut short");
    assert_eq!(put_of(&out[..16]), None, "no name length");
    let mut big = vec![0u8; BOX_MAX_BODY + 64];
    let chunk = vec![7u8; BOX_MAX_BODY - 16];
    let p = Put { offset: 0, total: chunk.len() as u64, name: b"n", chunk: &chunk };
    assert_eq!(put_body(&mut big, &p), None, "a body past BOX_MAX_BODY");
}

#[test]
fn a_get_asks_no_more_than_one_body_holds() {
    let mut out = [0u8; 32];
    let n = get_body(&mut out, 70_000, 4096, b"photo.jpg").unwrap();
    assert_eq!(get_of(&out[..n]), Some((70_000, 4096, &b"photo.jpg"[..])));
    let n = get_body(&mut out, 0, u32::MAX, b"p").unwrap();
    assert_eq!(get_of(&out[..n]), Some((0, GET_MAX, &b"p"[..])));
    assert_eq!(GET_MAX + 8, BOX_MAX_BODY, "total and bytes fill one body");
    let mut extra = out[..n].to_vec();
    extra.push(0);
    assert_eq!(get_of(&extra), None, "a byte after the name");
    let reply = [&9u64.to_le_bytes()[..], b"abc"].concat();
    assert_eq!(got_of(&reply), Some((9, &b"abc"[..])));
    assert_eq!(got_of(b"short"), None);
}

#[test]
fn drop_keep_and_room_read_back() {
    let mut out = [0u8; 8];
    let n = drop_body(&mut out, b"gone").unwrap();
    assert_eq!(drop_of(&out[..n]), Some(&b"gone"[..]));
    assert_eq!(drop_of(&out[..n - 1]), None);
    assert_eq!(drop_of(&[&out[..n], b"x"].concat()), None);
    assert_eq!(keep_of(&[KEEP_STATE]), Some(0));
    assert_eq!(keep_of(&[KEEP_ON]), Some(1));
    assert_eq!(keep_of(&[KEEP_FORGET]), Some(2));
    assert_eq!(keep_of(&[KEEP_SAVE]), Some(3));
    assert_eq!(keep_of(&[4]), None);
    assert_eq!(keep_of(&[]), None);
    assert_eq!(keep_of(&[0, 0]), None);
    assert_eq!(room_of(&room_body(5, 1 << 30)), Some((5, 1 << 30)));
    assert_eq!(room_of(&[0u8; 15]), None);
    assert_eq!(keep_reply_of(&[KEPT_KEPT, SAVED_UNFINISHED]), Some((1, 2)));
    assert_eq!(keep_reply_of(&[1]), None);
}

#[test]
fn every_status_has_its_own_short_words() {
    let all =
        [B_OK, E_NAME, E_EXIST, E_FULL, E_NOENT, E_NOHOME, E_ACCES, E_LEN, E_SEQ, E_IO, E_BUSY];
    let mut words: Vec<&str> = all.iter().map(|&s| says(s)).collect();
    assert!(words.iter().all(|w| !w.is_empty() && w.len() <= 40));
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), all.len());
    assert_eq!(says(200), "refused");
}
