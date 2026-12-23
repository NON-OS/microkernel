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

//! The edges of the derivation index and the thread table
//! (core::links, core::ipc::Ipc::running): a parent outside every live
//! table, or past the end of one, links its child under nothing and
//! leaves the dead table as it was, and a thread past the end of the
//! thread table is not running.

use super::core_rule::ipc::{reply, Ipc, IpcError, Msg};
use super::core_rule::links::{rebuild, Link};
use super::core_rule::{Cap, SlotRef, Table};

fn child_of(pid: u32, handle: u32) -> Cap {
    let at = SlotRef { pid, handle };
    Cap { object: 7, kind: 3, class: 2, rights: 0xF, badge: 0, parent: Some(at), born: 0 }
}

fn alone(t: &[Table], h: usize) -> bool {
    t[0].links[h] == Link::NONE
}

#[test]
fn a_parent_outside_every_live_table_links_its_child_under_nothing() {
    let mut t: Vec<Table> = (0..2).map(|_| Table::new(u64::MAX, 64)).collect();
    t[1].live = false;
    let past = t[0].links.len() as u32;
    t[0].slots[1] = Some(child_of(2, 1));
    t[0].slots[2] = Some(child_of(0, past));
    t[0].slots[3] = Some(child_of(1, 1));
    rebuild(&mut t);
    assert!(alone(&t, 1) && alone(&t, 2) && alone(&t, 3), "on no list");
    assert!(t[1].links.iter().all(|l| *l == Link::NONE), "the dead table is untouched");
}

#[test]
fn a_thread_past_the_end_of_the_thread_table_is_not_running() {
    let mut ipc = Ipc::new(2, 4);
    let mut clock = 1;
    assert_eq!(reply(&mut ipc, &mut clock, 2, Msg::EMPTY), Err(IpcError::NotRunning));
    assert_eq!(clock, 1);
}
