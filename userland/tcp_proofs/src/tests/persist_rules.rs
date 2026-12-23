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

//! The rules under the persist timer and the segment builder: only a closed
//! window with data queued and nothing in flight is stalled, the first probe
//! waits the timeout held to 1 ms..60 s, room is announced once it is worth
//! a segment or half the buffer, and a segment built over old bytes keeps
//! none of them.

use crate::peer::{LOCAL, REMOTE};
use crate::tcp::persist::{next_wait, stalled, worth_announcing, PERSIST_MAX_MS};
use crate::tcp::{build, parse, BuildRequest, FLAG_ACK};

#[test]
fn only_a_closed_window_with_data_and_nothing_in_flight_is_stalled() {
    assert!(stalled(0, 5, 5, 1));
    assert!(!stalled(100, 5, 5, 1), "the window is open");
    assert!(!stalled(0, 5, 6, 1), "a byte is in flight, its timer runs");
    assert!(!stalled(0, 5, 5, 0), "nothing to send");
}

#[test]
fn the_first_probe_waits_the_timeout_held_to_its_bounds() {
    assert_eq!(next_wait(0, 0), 1);
    assert_eq!(next_wait(0, 2 * PERSIST_MAX_MS), PERSIST_MAX_MS);
}

#[test]
fn room_is_announced_once_it_is_worth_a_segment_or_half_the_buffer() {
    assert!(!worth_announcing(400, 800, 1460, 1000), "400 is short of half of 1000");
    assert!(worth_announcing(400, 900, 1460, 1000));
    assert!(!worth_announcing(100, 200, 1460, 1000), "doubled, yet small");
}

#[test]
fn a_segment_built_over_old_bytes_keeps_none_of_them() {
    let req = BuildRequest {
        src: REMOTE,
        dst: LOCAL,
        src_port: 80,
        dst_port: 49152,
        seq: 1,
        ack: 2,
        flags: FLAG_ACK,
        window: 1000,
        options: &[],
        payload: b"abc",
    };
    let mut out = [0x5Au8; 23];
    assert_eq!(build(&req, &mut out).ok(), Some(23));
    assert_eq!(out[18..20], [0, 0], "no urgent pointer left behind");
    assert!(parse(&REMOTE, &LOCAL, &out).is_ok(), "the checksum is over what was built");
    assert!(build(&req, &mut [0u8; 22]).is_err(), "one byte short");
}
