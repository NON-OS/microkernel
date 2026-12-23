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

//! The loopback bounds at their edges (capsule_net_sockets
//! loopback/rules.rs): a datagram past the largest is refused, a stream
//! queue takes up to its room and an empty one takes any send, and an end
//! reads as finished only once nothing it holds is left unread.

use crate::loopback::rules::{
    dgram_fits, level, stream_fits, DGRAM_MAX, FINISHED, READABLE, STREAM_IN_MAX, WRITABLE,
};

#[test]
fn a_datagram_past_the_largest_is_refused() {
    assert!(dgram_fits(0, 0, DGRAM_MAX));
    assert!(!dgram_fits(0, 0, DGRAM_MAX + 1));
}

#[test]
fn a_stream_queue_takes_up_to_its_room_and_an_empty_one_takes_any_send() {
    assert!(stream_fits(0, STREAM_IN_MAX + 9), "nothing held: no wait that cannot end");
    assert!(stream_fits(1, STREAM_IN_MAX - 1));
    assert!(!stream_fits(1, STREAM_IN_MAX), "one past the room waits");
}

#[test]
fn an_end_reads_finished_only_once_nothing_is_left_unread() {
    assert_eq!(level(0, false, false), 0);
    assert_eq!(level(0, false, true), WRITABLE);
    assert_eq!(level(3, false, false), READABLE);
    assert_eq!(level(3, true, false), READABLE, "bytes before the end");
    assert_eq!(level(0, true, false), READABLE | FINISHED, "the end is a read");
}
