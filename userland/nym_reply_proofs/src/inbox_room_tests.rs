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

//! Mail is acknowledged only once it can reach the reader. Acknowledged and
//! then dropped from a full queue, it was lost: the sender, told it
//! arrived, never sent it again. A queue without room for the largest
//! message mail rebuilds to takes no fragment, and the fragment goes
//! unacknowledged, to be sent again (server/handlers/route_forward.rs).

use crate::state::rx_queue::{RxQueue, RX_BYTES_MAX, RX_DEPTH};

/// `reply::MESSAGE_MAX`, the largest message the fragments rebuild to.
const MESSAGE_MAX: usize = 512 * 1024;

#[test]
fn a_queue_has_room_until_a_message_would_drop_an_older_one() {
    let mut q = RxQueue::new();
    assert!(q.room_for(MESSAGE_MAX));
    for _ in 0..3 {
        assert!(q.push(vec![1; MESSAGE_MAX]));
    }
    assert!(q.room_for(MESSAGE_MAX), "a fourth fits in 2 MiB");
    assert!(q.push(vec![1; MESSAGE_MAX]));
    assert!(!q.room_for(1), "the bytes are spent");
    assert!(q.take(MESSAGE_MAX).is_some());
    assert!(q.room_for(MESSAGE_MAX), "the reader made room");
    assert_eq!(RX_BYTES_MAX, 4 * MESSAGE_MAX);
}

#[test]
fn a_queue_of_full_depth_has_no_room_even_for_a_byte() {
    let mut q = RxQueue::new();
    for _ in 0..RX_DEPTH {
        assert!(q.push(vec![2]));
    }
    assert!(!q.room_for(1));
}

#[test]
fn route_forward_asks_for_room_before_it_takes_or_acknowledges_a_fragment() {
    let src = include_str!("../../capsule_net_nym/src/server/handlers/route_forward.rs");
    let room = src.find("has_room(owner)").expect("no room asked");
    let collect = src.find("pending.collect(").expect("no collect");
    let ack = src.find("send_ack(&opened.ack)").expect("no ack");
    assert!(room < collect && room < ack, "a fragment taken before its room was asked");
    let reply = include_str!("../../capsule_net_nym/src/reply/reassemble/types.rs");
    assert!(reply.contains("pub const MESSAGE_MAX: usize = 512 * 1024;"));
}
