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

//! Notifications (Formal.Cap signal and wait): bits OR in, a wait takes
//! and clears them, rights and kinds are held, a refusal changes nothing.

use super::core_rule::ipc::{signal, wait, Ipc, IpcError, Notes, RIGHT_SIGNAL, RIGHT_WAIT};
use super::core_rule::{Cap, Table, KIND_ENDPOINT, KIND_NOTIFICATION};

fn world() -> (Vec<Table>, Ipc, Notes) {
    let mut t: Vec<Table> = (0..2).map(|_| Table::new(u64::MAX, 8)).collect();
    t[0].slots[1] = Some(Cap { object: 2, kind: KIND_NOTIFICATION, class: 3, rights: RIGHT_SIGNAL, badge: 0, parent: None, born: 0 });
    t[1].slots[1] = Some(Cap { object: 2, kind: KIND_NOTIFICATION, class: 3, rights: RIGHT_WAIT, badge: 0, parent: None, born: 0 });
    t[0].slots[2] = Some(Cap { object: 2, kind: KIND_ENDPOINT, class: 3, rights: 3, badge: 0, parent: None, born: 0 });
    t[0].slots[3] = Some(Cap { object: 9, kind: KIND_NOTIFICATION, class: 3, rights: 3, badge: 0, parent: None, born: 0 });
    (t, Ipc::new(2, 4), Notes::new(4))
}

#[test]
fn signals_accumulate_and_a_wait_takes_and_clears_them() {
    let (t, ipc, mut n) = world();
    let mut clock = 1;
    signal(&t, &ipc, &mut n, &mut clock, 0, 1, 0b0101).unwrap();
    signal(&t, &ipc, &mut n, &mut clock, 0, 1, 0b0110).unwrap();
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 1, 1), Ok(0b0111));
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 1, 1), Ok(0), "taken once");
    assert_eq!(clock, 5);
    assert_eq!(n.word, vec![0; 4]);
}

#[test]
fn rights_kinds_and_bounds_are_held_and_a_refusal_changes_nothing() {
    let (t, ipc, mut n) = world();
    let mut clock = 1;
    signal(&t, &ipc, &mut n, &mut clock, 0, 1, 1).unwrap();
    let before = (n.word.clone(), clock);
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 0, 1), Err(IpcError::NoRight), "signal-only holder");
    assert_eq!(signal(&t, &ipc, &mut n, &mut clock, 1, 1, 2), Err(IpcError::NoRight), "wait-only holder");
    assert_eq!(signal(&t, &ipc, &mut n, &mut clock, 0, 2, 2), Err(IpcError::NotNotification), "an endpoint");
    assert_eq!(signal(&t, &ipc, &mut n, &mut clock, 0, 3, 2), Err(IpcError::NotNotification), "past the table");
    assert_eq!(signal(&t, &ipc, &mut n, &mut clock, 0, 4, 2), Err(IpcError::Empty));
    assert_eq!(signal(&t, &ipc, &mut n, &mut clock, 5, 1, 2), Err(IpcError::NoCaller));
    assert_eq!((n.word.clone(), clock), before);
}

/// The badge of a minted notification capability goes in with every signal, so
/// a waiter can tell signallers apart whatever bits each one sends.
#[test]
fn a_badged_signal_carries_its_badge() {
    let (mut t, ipc, mut n) = world();
    let mut clock = 1;
    t[0].slots[4] = Some(Cap { object: 2, kind: KIND_NOTIFICATION, class: 3, rights: RIGHT_SIGNAL, badge: 0b1000_0000, parent: None, born: 0 });
    signal(&t, &ipc, &mut n, &mut clock, 0, 4, 0).unwrap();
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 1, 1), Ok(0b1000_0000), "no bits sent, the badge arrives");
    signal(&t, &ipc, &mut n, &mut clock, 0, 4, 0b1).unwrap();
    signal(&t, &ipc, &mut n, &mut clock, 0, 1, 0b10).unwrap();
    assert_eq!(wait(&t, &ipc, &mut n, &mut clock, 1, 1), Ok(0b1000_0011));
}
