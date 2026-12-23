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

//! Endpoint IPC against its model (src/capabilities/core/ipc): a minted
//! badge arrives with the message, an endpoint past the queue table is
//! none, and the queues match a first-in first-out model.

use super::core_rule::ipc::{
    receive, send, Ipc, IpcError, Received, Sent, TState, RIGHT_RECV, RIGHT_SEND,
};
use super::core_rule::{step, Call, Cap, Table, KIND_ENDPOINT};
use super::ipc_world::*;

#[test]
fn a_badge_minted_by_the_core_arrives_with_the_message() {
    let (mut t, mut ipc) = world(2);
    let mut clock = 1;
    step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 5, rights: RIGHT_SEND, badge: 0xBEEF })
        .unwrap();
    receive(&t, &mut ipc, &mut clock, 1, 1, 0).unwrap();
    send(&t, &mut ipc, &mut clock, 0, 5, msg(4), false).unwrap();
    assert_eq!(ipc.inbox[1].unwrap().badge, 0xBEEF);
}

#[test]
fn an_endpoint_past_the_queue_table_is_not_an_endpoint() {
    let (mut t, mut ipc) = world(2);
    t[0].slots[2] = Some(Cap {
        object: 128,
        kind: KIND_ENDPOINT,
        class: 2,
        rights: RIGHT_SEND,
        badge: 0,
        parent: None,
        born: 0,
    });
    let mut clock = 1;
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 2, msg(1), false), Err(IpcError::NotEndpoint));
}

#[test]
fn the_queues_match_a_first_in_first_out_model() {
    use std::collections::VecDeque;
    const N: usize = 12;
    let mut t: Vec<Table> = (0..N).map(|_| Table::new(u64::MAX, 8)).collect();
    for x in t.iter_mut() {
        for e in 0..3u64 {
            x.slots[1 + e as usize] = Some(Cap {
                object: e,
                kind: KIND_ENDPOINT,
                class: 2,
                rights: RIGHT_SEND | RIGHT_RECV,
                badge: e + 10,
                parent: None,
                born: 0,
            });
        }
    }
    let mut ipc = Ipc::new(N, 3);
    let mut clock = 1u64;
    let mut senders: Vec<VecDeque<(u32, u64)>> = vec![VecDeque::new(); 3];
    let mut receivers: Vec<VecDeque<u32>> = vec![VecDeque::new(); 3];
    let mut rng = 0x2545_F491_4F6C_DD1Du64;
    for i in 0..20_000u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let (p, e) = ((rng % N as u64) as u32, (rng >> 8) % 3);
        if ipc.th[p as usize] != TState::Running {
            continue;
        }
        if (rng >> 16) & 1 == 0 {
            let got = send(&t, &mut ipc, &mut clock, p, 1 + e as u32, msg(i), false).unwrap();
            match receivers[e as usize].pop_front() {
                Some(r) => {
                    assert_eq!(got, Sent::Delivered { to: r });
                    assert_eq!(ipc.inbox[r as usize].unwrap().msg.words[0], i);
                }
                None => {
                    assert_eq!(got, Sent::Blocked);
                    senders[e as usize].push_back((p, i));
                }
            }
        } else {
            let got = receive(&t, &mut ipc, &mut clock, p, 1 + e as u32, 0).unwrap();
            match senders[e as usize].pop_front() {
                Some((q, w)) => {
                    assert_eq!(got, Received::Took { from: q });
                    let d = ipc.inbox[p as usize].unwrap();
                    assert_eq!((d.badge, d.msg.words[0]), (e + 10, w));
                }
                None => {
                    assert_eq!(got, Received::Blocked);
                    receivers[e as usize].push_back(p);
                }
            }
        }
    }
}
