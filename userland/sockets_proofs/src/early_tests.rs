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

//! A caller that arrives before net.sockets has found its transports is
//! answered "no transport" under its own op and request id, and nothing it
//! sent is lost unanswered (capsule_net_sockets/src/early.rs).

use std::collections::VecDeque;

use crate::early::{refusal, wait_with, HDR_LEN};
use crate::protocol::{E_NO_TRANSPORT, MAGIC};

fn request(op: u16, id: u32) -> Vec<u8> {
    let mut r = vec![0u8; HDR_LEN];
    r[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&op.to_le_bytes());
    r[12..16].copy_from_slice(&id.to_le_bytes());
    r
}

#[test]
fn every_request_in_the_wait_is_answered_no_transport_under_its_id() {
    let mut queue: VecDeque<(u32, Vec<u8>)> =
        [(41, request(1, 7)), (0, request(2, 8)), (42, request(4, 9))].into();
    let mut rounds = 0;
    let mut answered = Vec::new();
    wait_with(
        || {
            rounds += 1;
            rounds > 4
        },
        |rx| match queue.pop_front() {
            Some((from, r)) => {
                rx[..r.len()].copy_from_slice(&r);
                (r.len() as i64, from)
            }
            None => (0, 0),
        },
        |to, tx| answered.push((to, tx.to_vec())),
    );
    assert!(queue.is_empty(), "a request left unread");
    let ids: Vec<(u32, u16, u16, u32)> = answered
        .iter()
        .map(|(to, tx)| {
            let le16 = |at: usize| u16::from_le_bytes([tx[at], tx[at + 1]]);
            (*to, le16(6), le16(8), u32::from_le_bytes(tx[12..16].try_into().unwrap()))
        })
        .collect();
    assert_eq!(
        ids,
        [(41, 1, E_NO_TRANSPORT, 7), (42, 4, E_NO_TRANSPORT, 9)],
        "the kernel is never answered"
    );
    assert!(answered.iter().all(|(_, tx)| tx[0..4] == MAGIC.to_le_bytes()));
}

#[test]
fn a_short_request_is_answered_with_zeros_where_it_said_nothing() {
    let mut rx = [0u8; HDR_LEN + 64];
    rx[..8].copy_from_slice(&request(3, 5)[..8]);
    let tx = refusal(&rx);
    assert_eq!((u16::from_le_bytes([tx[6], tx[7]]), &tx[12..16]), (3, &[0u8; 4][..]));
}

#[test]
fn the_capsule_waits_through_the_answering_wait() {
    let main = include_str!("../../capsule_net_sockets/src/main.rs");
    let wait = &main[main.find("fn wait_for_setup()").expect("the wait")..];
    assert!(wait.contains("early::wait_with(") && wait.contains("ipc_reply(sender, tx)"));
    assert!(!main.contains("ipc_recv(OWN_INBOX"), "a receive that answers nothing");
}
