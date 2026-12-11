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

//! Two threads of one group draw on one share: the enqueue path charges the
//! the thread group of the sender, not the pid in `from` (NKA-2026-007). The kernel
//! sources are read as text.

const TRAFFIC: &str = include_str!("../../../../src/ipc/nonos_inbox/inbox/traffic.rs");
const BOOKS: &str = include_str!("../../../../src/ipc/nonos_inbox/inbox/books.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn the_enqueue_charges_the_group_it_resolved() {
    let charged = at(TRAFFIC, "let sender = charged_to(&msg);");
    let admit = at(TRAFFIC, "q.held.admit_with(bytes, cap, groups, sender, own, charge(&msg))");
    let kept = at(TRAFFIC, "q.msgs.push_back((msg, sender, own));");
    assert!(charged < admit && admit < kept && kept < usize::MAX, "resolve, admit, keep");
}

#[test]
fn the_sender_is_the_thread_group_of_the_stamped_pid() {
    assert!(BOOKS.contains("group_of(budget::sender_of(&msg.from))"), "charged_to maps to a group");
    assert!(BOOKS.contains("p.thread_group_id()"), "group_of reads the thread group");
}
