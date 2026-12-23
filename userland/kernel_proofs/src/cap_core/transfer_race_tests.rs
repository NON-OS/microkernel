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

//! A revoke racing a capability in flight to another process
//! (core::rendezvous::send with a capability, core::revoke, under the one
//! lock the kernel holds): C sends S a copy derived from its notification
//! while another core revokes the root. Whichever goes first, neither C's
//! copy nor the one that landed in S outlives the revoke, and the state
//! stays whole.

use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::{Call, Cap, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;
const ROUNDS: usize = 2_000;
/// C: the endpoint of S (send and grant) at 1, its notification at 2, a
/// copy of it at 3. S lands what it is sent at its slot 4.
const ROOT: u32 = 2;
const COPY: u32 = 3;
const LAND: u32 = 4;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    let ep = Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1 | 4,
        badge: 3,
        parent: None,
        born: 0,
    };
    h.tables[C as usize].slots[1] = Some(ep);
    make(&mut h, C, KC, KIND_NOTIFICATION, ROOT).unwrap();
    let rights = h.tables[C as usize].slots[ROOT as usize].unwrap().rights;
    run(&mut h, C, KC, Call::Copy { src: ROOT, dst: COPY, rights }).unwrap();
    assert_eq!(receive(&mut h, S, KS, ST, 1, LAND).unwrap().now, Now::Wait);
    h
}

#[test]
fn no_capability_in_flight_outlives_a_revoke_raced_from_another_core() {
    for round in 0..ROUNDS {
        let held = Arc::new(Mutex::new(world()));
        let start = Arc::new(Barrier::new(2));
        let revoker = {
            let (held, start) = (Arc::clone(&held), Arc::clone(&start));
            thread::spawn(move || {
                start.wait();
                for _ in 0..round % 5 {
                    thread::yield_now();
                }
                run(&mut held.lock().unwrap(), C, KC, Call::Revoke { slot: ROOT }).unwrap();
            })
        };
        start.wait();
        let sent = send(&mut held.lock().unwrap(), C, KC, CT, 1, Msg::EMPTY, false, COPY);
        revoker.join().unwrap();
        let g = held.lock().unwrap();
        assert!(
            g.tables[C as usize].slots[ROOT as usize].is_some(),
            "round {round}: the root stays"
        );
        assert!(
            g.tables[C as usize].slots[COPY as usize].is_none(),
            "round {round}: C's copy outlived it"
        );
        assert!(
            g.tables[S as usize].slots[LAND as usize].is_none(),
            "round {round}: S's copy outlived it ({sent:?})"
        );
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "round {round}: {bad:?}");
    }
}
