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

//! The world the endpoint IPC tests share: tables that each hold the
//! endpoint EP at slot 1 with send and receive, over one table of queues.

use super::core_rule::ipc::{Ipc, Msg, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::{Cap, Table, KIND_ENDPOINT};

pub(super) const EP: u64 = 77;

pub(super) fn world(n: usize) -> (Vec<Table>, Ipc) {
    let mut t: Vec<Table> = (0..n).map(|_| Table::new(u64::MAX, 8)).collect();
    for x in t.iter_mut() {
        x.slots[1] = Some(Cap {
            object: EP,
            kind: KIND_ENDPOINT,
            class: 2,
            rights: RIGHT_SEND | RIGHT_RECV,
            badge: 0,
            parent: None,
            born: 0,
        });
    }
    (t, Ipc::new(n, 128))
}

pub(super) fn msg(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}
