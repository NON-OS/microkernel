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

//! hwreport --send pure half: every six-digit code reads back as its
//! number, every other line is refused by name, and every status the
//! carrier can answer has its own words.

use crate::pure::code::{code, line_done, Refused, LINE_MAX};
use crate::pure::sent::{words, EBUSY, EINVAL, EPERM, NOT_APPROVED, NOT_RECEIPT, NO_RELAY};
use crate::pure::sent::{FAILED, HELD, RELAY, ROUTE, UPLOADING};

#[test]
fn every_six_digit_code_reads_back() {
    for n in 0..1_000_000u32 {
        let typed = format!("{n:06}");
        assert_eq!(code(typed.as_bytes()), Ok(n), "{typed}");
    }
    assert_eq!(code(b"  042917\r\n"), Ok(42917), "spaces and the line's end");
}

#[test]
fn every_byte_in_every_place_but_a_digit_is_refused() {
    for at in 0..6 {
        for b in 0..=255u8 {
            let mut typed = *b"123456";
            typed[at] = b;
            // A space at either end leaves five digits: still refused.
            let read = code(&typed);
            assert_eq!(read.is_ok(), b.is_ascii_digit(), "{b:#x} at {at}");
            if !b.is_ascii_digit() {
                assert_eq!(read, Err(Refused::NotSixDigits), "{b:#x} at {at}");
            }
        }
    }
}

#[test]
fn lines_that_are_not_one_code_are_named() {
    assert_eq!(code(b""), Err(Refused::Empty));
    assert_eq!(code(b" \t\r\n"), Err(Refused::Empty));
    for bad in [&b"12345"[..], b"1234567", b"123 456", b"+12345", b"-12345", b"12345\0"] {
        assert_eq!(code(bad), Err(Refused::NotSixDigits), "{bad:?}");
    }
}

#[test]
fn a_line_is_done_at_its_end_or_its_length() {
    assert!(!line_done(b"12345"));
    assert!(line_done(b"123456\n") && line_done(b"123456\r"));
    assert!(line_done(&[b'1'; LINE_MAX]) && !line_done(&[b'1'; LINE_MAX - 1]));
}

#[test]
fn every_status_has_its_own_words() {
    let all = [NO_RELAY, ROUTE, RELAY, NOT_APPROVED, NOT_RECEIPT, EPERM, EBUSY, EINVAL];
    let said: Vec<&str> = all.iter().map(|s| words(*s)).collect();
    for (i, w) in said.iter().enumerate() {
        assert!(said[i + 1..].iter().all(|o| o != w), "{w}");
        assert_ne!(*w, words(-9999), "{w} is not the fallback");
    }
    // The stages of the wire (nonos_proof_abi::wire::fetch::Stage), held in send.rs.
    assert_eq!((UPLOADING, HELD, FAILED), (1, 3, 4));
}
