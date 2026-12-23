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

//! net.tcp's connection table rules, on the table itself: a connection is
//! reached and removed only by its owner, a port's listener is found among
//! its connections, a listener's half-open places hold only its own
//! unfinished children and give up the oldest, and a full table or an owner
//! at its share refuses another. What leaves the table takes its timers.

use crate::peer::{fresh, LOCAL, REMOTE};
use crate::state::{TimerKind, TABLE};
use crate::tcp::{Endpoint4, State, Tcb, HALF_OPEN_MAX, MAX_CONN_PER_PID};

fn tcb(state: State, port: u16) -> Tcb {
    let mut t = Tcb::listen(Endpoint4 { ip: LOCAL, port });
    t.state = state;
    t.remote = Endpoint4 { ip: REMOTE, port: 40000 };
    t
}

#[test]
fn a_connection_is_its_owners_and_a_listener_is_found_by_its_port() {
    let _g = fresh();
    let mut t = TABLE.lock();
    let h = t.insert(1, 0, tcb(State::Established, 80)).ok().expect("room");
    t.insert(1, 0, tcb(State::Listen, 81)).ok().expect("room");
    let l = t.insert(1, 0, tcb(State::Listen, 80)).ok().expect("room");
    assert!(t.owned_mut(2, h).is_none() && t.remove(2, h).is_err(), "another owner");
    assert_eq!(t.listener_for_mut(80).map(|e| e.handle), Some(l));
}

#[test]
fn half_open_places_hold_a_listeners_own_unfinished_children() {
    let _g = fresh();
    let mut t = TABLE.lock();
    let l = t.insert(1, 0, tcb(State::Listen, 80)).ok().expect("room");
    let other = t.insert(1, 0, tcb(State::SynReceived, 81)).ok().expect("room");
    t.arm_half_open(other, 0);
    let done = t.insert(1, l, tcb(State::Established, 80)).ok().expect("room");
    let kids: Vec<u32> = (0..HALF_OPEN_MAX as u64)
        .map(|i| {
            let h = t.insert(1, l, tcb(State::SynReceived, 80)).ok().expect("room");
            t.arm_half_open(h, 10 + i);
            h
        })
        .collect();
    t.make_half_open_room(l);
    let held: Vec<u32> = t.entries_mut().iter().map(|e| e.handle).collect();
    assert!(!held.contains(&kids[0]), "the oldest gave its place");
    assert!(kids[1..].iter().all(|k| held.contains(k)), "the rest kept theirs");
    assert!(held.contains(&other) && held.contains(&done), "not its own, or finished");
    assert_eq!(t.timers.deadline_of(kids[0], TimerKind::HalfOpen), None);
}

#[test]
fn a_full_table_or_an_owner_at_its_share_refuses_another() {
    let _g = fresh();
    let mut t = TABLE.lock();
    for owner in 0..8 {
        for _ in 0..MAX_CONN_PER_PID {
            t.insert(owner, 0, tcb(State::Established, 80)).ok().expect("room");
        }
        assert!(t.insert(owner, 0, tcb(State::Established, 80)).is_err(), "its share");
    }
    assert!(t.insert(9, 0, tcb(State::Established, 80)).is_err(), "no TIME-WAIT to give");
}

#[test]
fn an_orphan_leaves_the_table_with_its_timers() {
    let _g = fresh();
    let mut t = TABLE.lock();
    let h = t.insert(5, 0, tcb(State::FinWait2, 80)).ok().expect("room");
    t.timers.arm(h, TimerKind::FinWait2, 99);
    assert_eq!(t.take_orphans(|pid| pid != 5).len(), 1);
    assert_eq!(t.timers.deadline_of(h, TimerKind::FinWait2), None);
}
