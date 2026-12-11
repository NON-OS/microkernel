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

//! The deadline (EDF) scheduling class: admission control, the run queue
//! ordered by absolute deadline, runtime accounting and replenishment, and
//! statistics.

mod admission;
mod queue;
mod queue_ops;
mod runtime;
mod stats;
mod types;

pub use admission::{bandwidth_utilization, can_admit};
pub use queue::{init, spawn_deadline};
pub use queue_ops::{enqueue, has_runnable, pick_next, remove_task, task_count};
pub use runtime::{replenishment_timer, run_deadline_tasks, update_runtime};
pub use stats::get_stats;
pub use types::{AdmissionError, DeadlineStatsSnapshot};
