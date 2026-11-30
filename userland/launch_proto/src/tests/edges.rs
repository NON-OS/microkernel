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
//! The edges: every bound met exactly and missed by one, on the reading side
//! as on the writing side (mangled.rs takes the mangled messages).

use super::*;

#[test]
fn the_widest_list_reads_back_whole() {
    let long = [b'z'; LABEL_MAX];
    let widest = Entry { kind: Kind::Installed, open: true, label: &long };
    let b = list(7, &[widest; ENTRIES_MAX]);
    assert_eq!(b.len(), LIST_REPLY_MAX);
    let r = read_list_reply(&b, None).unwrap();
    assert_eq!(r.generation, 7);
    assert_eq!(r.entries().count(), ENTRIES_MAX);
    assert!(r.entries().all(|e| e == widest));
    let mut over = b.clone();
    over.extend_from_slice(&[1, 0, 1, b'a']);
    over[4..6].copy_from_slice(&((ENTRIES_MAX + 1) as u16).to_le_bytes());
    assert_eq!(read_list_reply(&over, None).unwrap_err(), WireError::Count);
}

#[test]
fn a_label_of_label_max_reads_and_one_more_is_refused() {
    let mut b = vec![1, 0, 0, 0, 1, 0, 1, 0, LABEL_MAX as u8];
    b.extend_from_slice(&[b'a'; LABEL_MAX]);
    assert_eq!(read_list_reply(&b, None).unwrap().entries().next().unwrap().label.len(), LABEL_MAX);
    b[8] = (LABEL_MAX + 1) as u8;
    b.push(b'a');
    assert_eq!(read_list_reply(&b, None).unwrap_err(), WireError::Label);
    assert!(read_launch_request(&[b'a'; LABEL_MAX]).is_ok());
    assert_eq!(read_launch_request(&[b'a'; LABEL_MAX + 1]), Err(WireError::Label));
}

#[test]
fn a_label_with_any_control_byte_is_refused_and_utf8_is_kept() {
    for c in (0u8..0x20).chain([0x7F]) {
        let label = [b'a', c, b'b'];
        assert_eq!(read_launch_request(&label), Err(WireError::Label), "byte {c:#x}");
    }
    let name = "Rechner Ü".as_bytes();
    assert_eq!(read_launch_request(name), Ok(name));
}

#[test]
fn words_of_words_max_round_trip_and_one_more_is_refused() {
    let mut out = [0u8; LAUNCH_REPLY_MAX + 1];
    let words = [b'w'; WORDS_MAX];
    let n = write_launch_reply(&mut out, Status::Refused, &words).unwrap();
    assert_eq!(n, LAUNCH_REPLY_MAX);
    assert_eq!(read_launch_reply(&out[..n]), Ok((Status::Refused, &words[..])));
    let more = [b'w'; WORDS_MAX + 1];
    assert_eq!(write_launch_reply(&mut out, Status::Refused, &more), Err(WireError::Words));
    let mut small = [0u8; LAUNCH_REPLY_MAX - 1];
    assert_eq!(write_launch_reply(&mut small, Status::Refused, &words), Err(WireError::Room));
}
