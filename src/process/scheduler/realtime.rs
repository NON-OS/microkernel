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

//! The realtime class: its own run queue, `spawn_realtime` for
//! `Priority::RealTime` tasks, `run_realtime_tasks` running each until
//! complete, and whether any is queued.

use super::runqueue::RunQueue;
use super::task::{Priority, Task};
use core::sync::atomic::{AtomicBool, Ordering};
use spin::{Mutex, Once};

static REALTIME_RUNQUEUE: Once<Mutex<RunQueue>> = Once::new();

/// Whether a task is queued, written under the lock of the queue and read by the
/// tick without it: a tick may interrupt the holder on its own CPU.
static QUEUED: AtomicBool = AtomicBool::new(false);

fn get_rt_queue() -> &'static Mutex<RunQueue> {
    REALTIME_RUNQUEUE.call_once(|| Mutex::new(RunQueue::new()))
}

pub fn init() {
    let mut rq = get_rt_queue().lock();
    rq.clear();
    QUEUED.store(false, Ordering::Release);
}

pub fn spawn_realtime(task: Task) {
    if task.priority == Priority::RealTime {
        let mut rq = get_rt_queue().lock();
        rq.push(task);
        QUEUED.store(true, Ordering::Release);
    }
}

pub fn run_realtime_tasks() {
    let mut rq = get_rt_queue().lock();
    while let Some(mut task) = rq.pop() {
        task.run();
        if !task.is_complete() {
            rq.push(task);
        }
    }
    QUEUED.store(false, Ordering::Release);
}

/// Asked by every tick, so it takes no lock.
pub fn has_realtime_tasks() -> bool {
    QUEUED.load(Ordering::Acquire)
}
