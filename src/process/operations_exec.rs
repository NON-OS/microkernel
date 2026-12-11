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

//! Every process in the table as a `Process` record, for the walks that
//! wipe each one at shutdown and audit its kernel stack.

extern crate alloc;

use alloc::vec::Vec;

pub fn enumerate_all_processes() -> Vec<super::types::Process> {
    super::core::get_process_table()
        .get_all_processes()
        .into_iter()
        .map(|pcb| {
            let name = pcb.name.lock().clone();
            super::types::Process::new(pcb.pid, name, Some(pcb))
        })
        .collect()
}
