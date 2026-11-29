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

//! The demand-fault budget, held per thread group (demand_book.rs). Called
//! under the paging lock, with the group already resolved, so it takes the
//! process table's read lock only to ask whether a slot's group is gone.

use spin::Mutex;

use super::demand_book::{Book, Charge};

static BUDGET: Mutex<Book> = Mutex::new(Book::new());

/// Charge one demand-filled page to `group`. False once the group is over
/// its budget: the fault is refused and the fault path ends the thread.
pub(super) fn charge(group: u32) -> bool {
    let charged = BUDGET.lock().charge(group, |g| crate::process::core::PROCESS_TABLE.has_group(g));
    let said: &[u8] = match charged {
        Charge::Admitted => return true,
        Charge::NoGroup
        | Charge::Spent { first: false }
        | Charge::OverflowSpent { first: false } => return false,
        Charge::Spent { first: true } => b"[DEMAND-CAP] thread group's page budget spent, group=",
        Charge::OverflowSpent { first: true } => {
            b"[DEMAND-CAP] tracking table saturated, overflow budget spent, group="
        }
    };
    let mut l = crate::sys::serial::Line::new();
    l.str(said).hex(group as u64).end();
    false
}
