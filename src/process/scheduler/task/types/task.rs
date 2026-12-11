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

//! `Task`: a scheduler task, a function with a priority, affinity and
//! policy, and its deadline parameters when it has them.

use super::affinity::CpuAffinity;
use super::deadline_types::{DeadlineFlags, DeadlineParams};
use super::priority::{Priority, SchedPolicy};

pub struct Task {
    pub id: u64,
    pub name: &'static str,
    pub func: Option<fn()>,
    pub priority: Priority,
    pub affinity: CpuAffinity,
    pub complete: bool,
    pub policy: SchedPolicy,
    pub deadline_params: Option<DeadlineParams>,
    pub exec_start: u64,
    pub sum_exec_runtime: u64,
}

impl Task {
    pub fn spawn(
        name: &'static str,
        func: fn(),
        priority: Priority,
        affinity: CpuAffinity,
    ) -> Self {
        Self {
            id: 0,
            name,
            func: Some(func),
            priority,
            affinity,
            complete: false,
            policy: SchedPolicy::Normal,
            deadline_params: None,
            exec_start: 0,
            sum_exec_runtime: 0,
        }
    }

    pub fn spawn_deadline(
        name: &'static str,
        func: fn(),
        affinity: CpuAffinity,
        runtime: u64,
        deadline: u64,
        period: u64,
    ) -> Self {
        Self {
            id: 0,
            name,
            func: Some(func),
            priority: Priority::Deadline,
            affinity,
            complete: false,
            policy: SchedPolicy::Deadline,
            deadline_params: Some(DeadlineParams::new(runtime, deadline, period)),
            exec_start: 0,
            sum_exec_runtime: 0,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.complete
    }
    pub fn is_deadline(&self) -> bool {
        self.policy == SchedPolicy::Deadline && self.deadline_params.is_some()
    }
    pub fn is_throttled(&self) -> bool {
        self.deadline_params
            .as_ref()
            .map(|d| d.flags.contains(DeadlineFlags::THROTTLED))
            .unwrap_or(false)
    }
}
