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

//! The IPC call path: `sys_ipc_call` with its correlation tokens, settle and
//! verdict logic, give-up and silence tracking, and late-drop accounting.

mod given_up;
mod late_drops;
mod marks;
mod settle;
mod silence;
mod silence_table;
mod stall_said;
mod sys_ipc_call;
mod token;
mod verdict;

pub(super) use late_drops::note_drop;
pub(super) use stall_said::{undelivered, Undelivered};
pub use sys_ipc_call::sys_ipc_call;
