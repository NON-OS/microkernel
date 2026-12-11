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

//! `spawn_module_task`: creates a module task at an entry point and stack,
//! records it under the module id, and hands it to the scheduler.

use super::super::core::spawn;
use super::super::task::Task;
use super::super::types::ModuleTaskResult;
use super::state::{MODULE_TASKS, NEXT_MODULE_TASK_ID};
use alloc::collections::BTreeSet;
use core::sync::atomic::Ordering;

/// # Safety
/// As Task::new_module_task for `entry_point`.
pub unsafe fn spawn_module_task(
    module_id: u64,
    entry_point: u64,
    stack_pointer: u64,
    priority: u8,
) -> ModuleTaskResult<u64> {
    let task_id = NEXT_MODULE_TASK_ID.fetch_add(1, Ordering::SeqCst);
    // SAFETY: the contract of this fn, passed on.
    let task =
        unsafe { Task::new_module_task(task_id, module_id, entry_point, stack_pointer, priority) };
    {
        let mut module_tasks = MODULE_TASKS.write();
        module_tasks.entry(module_id).or_insert_with(BTreeSet::new).insert(task_id);
    }
    spawn(task);
    Ok(task_id)
}
