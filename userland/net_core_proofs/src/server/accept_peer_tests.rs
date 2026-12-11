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

//! NKA-2026-143: an ACCEPT answer names the peer after the new handle, and
//! a reader that takes the handle alone still reads it first.

use super::passive_body::accept_reply;

const ACCEPT: &str = include_str!("../../../capsule_net_core/src/server/handlers/tcp/accept.rs");

#[test]
fn the_answer_is_the_handle_then_the_peer() {
    let body = accept_reply(0x0102_0304, [192, 0, 2, 7], 49_152);
    assert_eq!(body[..4], 0x0102_0304u32.to_le_bytes());
    assert_eq!(body[4..8], [192, 0, 2, 7]);
    assert_eq!(body[8..], 49_152u16.to_le_bytes());
}

#[test]
fn the_handler_answers_with_the_peer_of_the_connection_it_hands_over() {
    let s: String = ACCEPT.split_whitespace().collect();
    assert!(
        s.contains("letpeer=sockets.get::<Socket>(h).remote_endpoint();"),
        "the peer is not read"
    );
    assert!(s.contains("letbody=accept_reply(child,ip,port);"), "the answer is the handle alone");
    assert!(
        s.contains("handles::alloc_passive(sender_pid,h).map(|c|(c,ip,port))"),
        "the peer of another handle"
    );
}
