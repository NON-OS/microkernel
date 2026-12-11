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

//! The place of a process in the core (src/capabilities/core/life.rs): opened
//! clean, closed with nothing it held or waited on left behind.

use super::core_rule::ipc::{receive, send, Msg, Received, Sent, TState, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{close, open, Held};
use super::core_rule::{step, Call, Cap, SlotRef, KIND_ENDPOINT};

const KEY: usize = 0x1000;

fn held(n: u32) -> Held {
    let mut h = Held::new(4, 0);
    for p in 0..n {
        open(&mut h, p, KEY, u64::MAX, 8);
        h.tables[p as usize].slots[1] = Some(Cap { object: 1, kind: KIND_ENDPOINT, class: 2, rights: RIGHT_SEND | RIGHT_RECV, badge: 0, parent: None, born: 0 });
    }
    h
}

#[test]
fn a_closed_process_leaves_its_derived_capabilities_on_its_parents() {
    let mut h = held(1);
    let c = &mut h.clock;
    step(&mut h.tables, c, 0, Call::Copy { src: 1, dst: 2, rights: RIGHT_SEND }).unwrap();
    step(&mut h.tables, c, 0, Call::Copy { src: 2, dst: 3, rights: RIGHT_SEND }).unwrap();
    open(&mut h, 1, KEY, u64::MAX, 8);
    h.tables[1].slots[4] = Some(Cap { parent: Some(SlotRef { pid: 0, handle: 3 }), ..h.tables[0].slots[3].unwrap() });
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut h.tables);
    close(&mut h, 0, KEY);
    assert!(!h.tables[0].live && h.tables[0].slots.is_empty());
    let kept = h.tables[1].slots[4].expect("another process keeps what it holds");
    assert_eq!(kept.parent, None, "every ancestor was in the closed table, so none dangles");
}

#[test]
fn a_caller_waiting_on_a_dead_servers_reply_runs_again() {
    let mut h = held(2);
    let c = &mut h.clock;
    assert_eq!(receive(&h.tables, &mut h.ipc, c, 1, 1, 0), Ok(Received::Blocked));
    assert_eq!(send(&h.tables, &mut h.ipc, c, 0, 1, Msg::EMPTY, true), Ok(Sent::Delivered { to: 1 }));
    assert_eq!(h.ipc.th[0], TState::ReplyWait { server: 1 });
    close(&mut h, 1, KEY);
    assert_eq!(h.ipc.th[0], TState::Running);
    assert_eq!(h.ipc.reply_to[1], None);
}

#[test]
fn a_blocked_process_that_ends_leaves_its_queue() {
    let mut h = held(3);
    let c = &mut h.clock;
    receive(&h.tables, &mut h.ipc, c, 1, 1, 0).unwrap();
    receive(&h.tables, &mut h.ipc, c, 2, 1, 0).unwrap();
    close(&mut h, 1, KEY);
    assert_eq!(send(&h.tables, &mut h.ipc, &mut h.clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Delivered { to: 2 }));
    assert_eq!(send(&h.tables, &mut h.ipc, &mut h.clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Blocked));
}

#[test]
fn a_second_close_does_nothing_and_a_reused_pid_starts_clean() {
    let mut h = held(2);
    let c = &mut h.clock;
    receive(&h.tables, &mut h.ipc, c, 1, 1, 0).unwrap();
    close(&mut h, 1, KEY);
    let clock = h.clock;
    close(&mut h, 1, KEY);
    assert_eq!(h.clock, clock);
    open(&mut h, 1, KEY, 0b100, 16);
    assert!(h.tables[1].live && h.tables[1].mask == 0b100 && h.tables[1].slots.len() == 16);
    assert!(h.tables[1].slots.iter().all(Option::is_none));
    assert_eq!((h.ipc.th[1], h.ipc.reply_to[1], h.ipc.inbox[1]), (TState::Running, None, None));
    close(&mut h, 9, KEY);
}

#[test]
fn a_table_closed_with_the_clock_spent_still_relinks_what_it_held() {
    let mut h = Held::new(0, 0);
    open(&mut h, 1, KEY, u64::MAX, 4);
    open(&mut h, 2, KEY + 1, u64::MAX, 4);
    let root = Cap { object: 7, kind: KIND_ENDPOINT, class: 2, rights: 7, badge: 0, parent: None, born: 0 };
    h.tables[1].slots[1] = Some(root);
    h.tables[2].slots[1] = Some(Cap { parent: Some(SlotRef { pid: 1, handle: 1 }), born: 1, ..root });
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut h.tables);
    h.clock = u64::MAX;
    close(&mut h, 1, KEY);
    assert!(!h.tables[1].live);
    assert_eq!(h.tables[2].slots[1].unwrap().parent, None, "its child hangs off its parent, not a dead slot");
}
