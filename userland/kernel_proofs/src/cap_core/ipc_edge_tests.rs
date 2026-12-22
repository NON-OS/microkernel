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

//! Edges of signal and transfer the other IPC tests leave open: bits that
//! overlap the badge of a signal keep it, as an OR does and a toggle does
//! not, and a receiver whose landing lies past its table is handed nothing.

use super::core_rule::ipc::{
    receive, signal, transfer, wait, Ipc, IpcError, Notes, TState, RIGHT_GRANT, RIGHT_RECV,
    RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT,
};
use super::core_rule::{Cap, Table, KIND_ENDPOINT, KIND_NOTIFICATION};

fn cap(object: u64, kind: u8, rights: u16, badge: u64) -> Option<Cap> {
    Some(Cap { object, kind, class: 3, rights, badge, parent: None, born: 0 })
}

fn tables() -> Vec<Table> {
    (0..2).map(|_| Table::new(u64::MAX, 8)).collect()
}

#[test]
fn bits_that_overlap_the_badge_keep_it() {
    let mut t = tables();
    t[0].slots[1] = cap(2, KIND_NOTIFICATION, RIGHT_SIGNAL, 0b100);
    t[1].slots[1] = cap(2, KIND_NOTIFICATION, RIGHT_WAIT, 0);
    let (ipc, mut n, mut clock) = (Ipc::new(2, 4), Notes::new(4), 1);
    signal(&t, &ipc, &mut n, &mut clock, 0, 1, 0b101).unwrap();
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 1, 1), Ok(0b101), "OR, never a toggle");
}

#[test]
fn a_landing_past_the_receivers_table_takes_nothing() {
    let mut t = tables();
    for x in t.iter_mut() {
        x.slots[1] = cap(3, KIND_ENDPOINT, RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT, 0);
    }
    t[0].slots[2] = cap(40, KIND_NOTIFICATION, 0x3, 9);
    let (mut ipc, mut clock) = (Ipc::new(2, 8), 10);
    receive(&t, &mut ipc, &mut clock, 1, 1, 6).unwrap();
    ipc.th[1] = TState::RecvBlocked { ep: 3, h: 1, land: 99 };
    let before = t[1].slots.clone();
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoLanding));
    assert_eq!(t[1].slots, before);
}
