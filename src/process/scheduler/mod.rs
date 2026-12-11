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

//! Canonical scheduler authority. Dispatcher loop (core), realtime and
//! deadline tier schedulers, preemption path and PID run queue (dispatch).
//! All lifted out of src/sched during Phase 1.

extern crate alloc;

pub mod api;
pub mod contract;
pub mod core;
pub mod cpu_stats;
pub mod deadline;
pub mod dispatch;
pub mod loadavg;
pub mod module_tasks;
pub mod preemption;
pub mod realtime;
pub mod runqueue;
pub mod selection;
pub mod stats;
pub mod task;
pub mod types;

pub use runqueue::RunQueue;
