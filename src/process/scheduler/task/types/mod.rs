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

//! The task type modules: affinity, deadline types, priority and policy,
//! `Task`, and its run method.

mod affinity;
mod deadline_types;
mod priority;
mod task;
mod task_run;

pub use affinity::CpuAffinity;
pub use deadline_types::{DeadlineFlags, DeadlineParams};
pub use priority::{Priority, SchedPolicy};
pub use task::Task;
