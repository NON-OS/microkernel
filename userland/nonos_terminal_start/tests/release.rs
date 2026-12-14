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
//! The Marketplace window asks the Terminal to start an app built and
//! The frames of a release from another machine: each reads back whole, a
//! frame cut, padded, of another request or of another op is no frame, and
//! the record is the one the kernel reads at ASK_ENROL.

use nonos_terminal_start::{
    answer, enrol, parse_reply, parse_start_release, record, refused, release_number, request,
    start_release, Enrol, Reply, Status, OP_START_RELEASE, RECORD_LEN, SENTENCE_MAX, TRAILER_LEN,
};

const ENROL_RS: &str = include_str!("../../../src/syscall/microkernel/workbench_consent/enrol.rs");

fn checked() -> Enrol {
    let m = [0x5a; 32];
    let record = record(&m, 0x3d, &[7u8; TRAILER_LEN]).unwrap();
    Enrol { publisher: [9; 32], record }
}

#[test]
fn the_record_is_the_one_the_kernel_reads() {
    assert_eq!(TRAILER_LEN, nonos_attest_path::LEN_V5);
    assert!(ENROL_RS.contains("pub const ENROL_LEN: usize = 32 + 8 + 8 + LEN_V5;"));
    assert!(ENROL_RS.contains("let (caps, release) = (word(&raw[32..40]), word(&raw[40..48]));"));
    assert_eq!(RECORD_LEN, 314);
    let mut m = [0u8; 32];
    m[..8].copy_from_slice(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]);
    let r = record(&m, 0x3d, &[7u8; TRAILER_LEN]).unwrap();
    assert_eq!(&r[..32], &m);
    assert_eq!(u64::from_le_bytes(r[32..40].try_into().unwrap()), 0x3d);
    assert_eq!(u64::from_le_bytes(r[40..48].try_into().unwrap()), 0x0123_4567_89ab_cdef);
    assert_eq!(release_number(&m), u64::from_str_radix("0123456789abcdef", 16).unwrap());
    assert!(r[48..].iter().all(|b| *b == 7));
    assert_eq!(record(&m, 0, &[7u8; TRAILER_LEN - 1]), None);
    assert_eq!(record(&m, 0, &[7u8; TRAILER_LEN + 1]), None);
}

#[test]
fn each_answer_reads_back_whole_and_only_for_its_request() {
    let e = checked();
    assert_eq!(e.measurement(), [0x5a; 32]);
    assert_eq!(parse_reply(&enrol(4, &e), 4), Some(Reply::Enrol(Box::new(e.clone()))));
    assert_eq!(parse_reply(&enrol(4, &e), 5), None);
    let no = refused(4, "the trailer is not the one the listing names");
    let said = b"the trailer is not the one the listing names";
    assert_eq!(parse_reply(&no, 4), Some(Reply::Refused(&said[..])));
    assert_eq!(parse_reply(&answer(4, Status::Busy), 4), Some(Reply::Started(-16)));
    assert_eq!(parse_reply(&request(4, b"notes").unwrap(), 4), None);
}

#[test]
fn a_cut_padded_or_flagged_answer_is_no_answer() {
    for f in [enrol(4, &checked()), refused(4, "no"), answer(4, Status::Started)] {
        assert_eq!(parse_reply(&f[..f.len() - 1], 4), None);
        let mut more = f.clone();
        more.push(0);
        assert_eq!(parse_reply(&more, 4), None);
        let mut flagged = f.clone();
        flagged[6] = 1;
        assert_eq!(parse_reply(&flagged, 4), None);
    }
    let mut bad = refused(4, "ab");
    *bad.last_mut().unwrap() = 0xff;
    assert_eq!(parse_reply(&bad, 4), None, "a sentence is UTF-8");
}

#[test]
fn a_long_sentence_is_cut_on_a_character_boundary() {
    let long = format!("a{}", "\u{e9}".repeat(SENTENCE_MAX));
    let frame = refused(1, &long);
    let Some(Reply::Refused(text)) = parse_reply(&frame, 1) else { panic!("no refusal") };
    assert_eq!(text.len(), SENTENCE_MAX - 1, "the half character is dropped");
    assert!(core::str::from_utf8(text).is_ok());
}

#[test]
fn the_release_start_names_one_app_and_is_not_a_start() {
    let f = start_release(8, b"notes").unwrap();
    assert_eq!(u16::from_le_bytes([f[4], f[5]]), OP_START_RELEASE);
    assert_eq!(parse_start_release(&f), Some((8, &b"notes"[..])));
    assert_eq!(nonos_terminal_start::parse_request(&f), None);
    assert_eq!(parse_start_release(&request(8, b"notes").unwrap()), None);
    assert_eq!(start_release(8, b"Not/A/Name"), None);
}
