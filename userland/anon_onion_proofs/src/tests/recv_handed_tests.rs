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

//! What a read copies out of a stream stays there until its answer reaches
//! the reader (stream/handed.rs). Before, the read drained the bytes and
//! then answered, so a reader that had given up waiting lost them, and the
//! stream a piece the far end would never send again.

use crate::stream::Stream;

const RECV: &str = include_str!("../../../capsule_net_anon/src/server/handlers/recv.rs");
const RUNNER: &str = include_str!("../../../capsule_net_anon/src/server/runner.rs");

fn stream_with(bytes: &[u8]) -> Stream {
    let mut s = Stream::new(1, 9);
    s.inbound.extend_from_slice(bytes);
    s
}

#[test]
fn bytes_whose_answer_never_arrived_are_read_again() {
    let mut s = stream_with(b"hello world");
    s.hand(5);
    s.settle(false);
    assert_eq!(s.inbound, b"hello world", "kept for the next read");
    assert_eq!(s.handed, 0);
}

#[test]
fn bytes_whose_answer_arrived_are_dropped_once() {
    let mut s = stream_with(b"hello world");
    s.hand(6);
    s.settle(true);
    assert_eq!(s.inbound, b"world");
    s.settle(true);
    assert_eq!(s.inbound, b"world", "a second settle drops nothing more");
}

#[test]
fn the_read_copies_and_the_loop_drops_only_after_the_answer() {
    assert!(RECV.contains("stream.hand(take)"));
    assert!(!RECV.contains("inbound.drain("), "the read drops nothing itself");
    let answer = RUNNER.find("let delivered = respond_to(").expect("answered by its request");
    let settle = RUNNER.find("stream.settle(delivered)").expect("settled by delivery");
    assert!(answer < settle);
}
