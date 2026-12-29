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

//! The transmit timestamp of an NTP request is a random word, never the
//! clock: zero is passed over, a CPU that gives nothing sends nothing.

use crate::ntp_nonce::{cpu_word, nonce, TRIES};
use crate::sntp::{build_request, parse_reply};

#[test]
fn the_nonce_is_the_first_word_that_is_not_zero_big_endian() {
    let mut words = [Some(0), None, Some(0x0102_0304_0506_0708)].into_iter();
    assert_eq!(nonce(TRIES, || words.next().flatten()), Some([1, 2, 3, 4, 5, 6, 7, 8]));
}

#[test]
fn a_cpu_that_gives_nothing_or_only_zero_gives_no_nonce() {
    let mut asked = 0;
    assert_eq!(
        nonce(TRIES, || {
            asked += 1;
            None
        }),
        None
    );
    assert_eq!(asked, TRIES, "it asks TRIES times, then gives up");
    assert_eq!(nonce(TRIES, || Some(0)), None);
    assert_eq!(nonce(0, || Some(7)), None);
}

#[test]
fn the_request_carries_the_nonce_and_nothing_of_the_clock() {
    let n = [9, 8, 7, 6, 5, 4, 3, 2];
    let req = build_request(n);
    assert_eq!(&req[40..48], &n);
    assert!(req[1..40].iter().all(|b| *b == 0), "no other time or field of this machine");
    // A reply must echo it as its originate time.
    let mut reply = [0u8; 48];
    reply[0] = 0x24;
    reply[1] = 2;
    reply[24..32].copy_from_slice(&n);
    reply[40..44].copy_from_slice(&0xEA00_0000u32.to_be_bytes());
    assert!(parse_reply(&reply, &n).is_ok());
    assert!(parse_reply(&reply, &[1; 8]).is_err());
}

#[test]
fn the_cpu_word_of_this_host_differs_from_draw_to_draw_when_it_has_one() {
    let (a, b) = (cpu_word(), cpu_word());
    if let (Some(a), Some(b)) = (a, b) {
        assert_ne!(a, b);
    }
}
