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

//! Job control: stopping and continuing a process's threads, for a shell's
//! Ctrl-Z, `fg` and `bg` (`MkJob`, docs/kernel/job-control-stop.md).
//!
//! A stopped thread keeps its scheduling state. It may be Ready and queued,
//! asleep, or blocked; only the flag beside that state changes. The one
//! place a thread is made Running, `claim`, and the one place a preempted
//! thread runs on, `run_on`, refuse a flagged thread under the state lock
//! the flag is written under. So stopping and continuing touch nothing else:
//! no queue, no deadline, no wake, no register is rewritten, and a wake that
//! arrives while stopped is not lost; it is held in the state it set.

mod cont;
mod flag;
mod stop;

pub use cont::{continue_group, continue_stopped_orphan};
pub use flag::{clear_stopped, for_each_in_group, set_stopped};
pub use stop::{stop_group, StopRefused, JOB_STOP_WAIT_MS};
