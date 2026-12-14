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

//! Making endpoints and notifications (core::make, core::create,
//! core::objects): the root capability `Formal.Cap.Step.create` puts in an
//! empty slot the class mask admits, and a refused make takes no object.
//! What a sweep frees, and the ids made after it, are in sweep_tests.rs.

use super::core_rule::ipc::{send, Msg, Sent, TState};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::{Cap, CapError, KIND_ENDPOINT, KIND_NOTIFICATION};

const A: u32 = 1;
const KEY: usize = 0xA000;
const IPC_MASK: u64 = 1 << CLASS_IPC;

fn held(mask: u64) -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, mask, 8);
    h
}

#[test]
fn an_endpoint_is_made_as_the_root_capability_with_every_right() {
    let mut h = held(IPC_MASK);
    let born = h.clock;
    let id = make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    let k = h.tables[A as usize].slots[2].unwrap();
    assert_eq!(
        k,
        Cap {
            object: id,
            kind: KIND_ENDPOINT,
            class: CLASS_IPC,
            rights: 7,
            badge: 0,
            parent: None,
            born
        }
    );
    assert_eq!(h.clock, born + 1);
    let n = make(&mut h, A, KEY, KIND_NOTIFICATION, 3).unwrap();
    assert_ne!(n, id);
    assert_eq!(h.tables[A as usize].slots[3].unwrap().rights, 3);
}

#[test]
fn a_made_endpoint_carries_a_send() {
    let mut h = held(IPC_MASK);
    make(&mut h, A, KEY, KIND_ENDPOINT, 1).unwrap();
    let sent = send(&h.tables, &mut h.ipc, &mut h.clock, A, 1, Msg::EMPTY, false);
    assert_eq!(sent, Ok(Sent::Blocked));
}

#[test]
fn a_refused_make_takes_no_object_and_changes_nothing() {
    let mut h = held(0);
    assert_eq!(make(&mut h, A, KEY, KIND_ENDPOINT, 1), Err(MakeError::Cap(CapError::ClassDenied)));
    let mut h2 = held(IPC_MASK);
    h2.tables[A as usize].slots[1] =
        Some(Cap { object: 9, kind: 0, class: 0, rights: 0, badge: 0, parent: None, born: 0 });
    assert_eq!(make(&mut h2, A, KEY, KIND_ENDPOINT, 1), Err(MakeError::Cap(CapError::Occupied)));
    assert_eq!(make(&mut h2, A, KEY, KIND_ENDPOINT, 8), Err(MakeError::Cap(CapError::BadHandle)));
    assert_eq!(make(&mut h2, A, KEY, 5, 2), Err(MakeError::NotMade));
    assert_eq!(make(&mut h2, A, 0xB000, KIND_ENDPOINT, 2), Err(MakeError::Cap(CapError::NoCaller)));
    for x in [&h, &h2] {
        assert!(x.objects.used.iter().all(|u| !u), "no object taken");
        assert_eq!(x.clock, 1);
    }
}

#[test]
fn a_process_with_a_thread_blocked_in_ipc_still_makes() {
    let mut h = held(IPC_MASK);
    h.ipc.th[A as usize] = TState::ReplyWait { server: 2 };
    assert!(
        make(&mut h, A, KEY, KIND_ENDPOINT, 1).is_ok(),
        "another thread makes; IPC state is per thread"
    );
}
