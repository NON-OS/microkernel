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

//! The development line for the end of each process (`end_said_rule`),
//! from the teardown every end passes (`teardown::end_record`). At most
//! `MOST` lines a boot.

use core::sync::atomic::{AtomicU32, Ordering};

use super::end_said_rule::{by, is_process, line};
use crate::process::core::PROCESS_TABLE;
use crate::process::nonos_core::ProcessControlBlock;

const MOST: u32 = 1024;
static SAID: AtomicU32 = AtomicU32::new(0);

pub(super) fn say(pcb: &ProcessControlBlock, status: i32, by_signal: bool) {
    if !cfg!(feature = "capsule-serial-debug") {
        return;
    }
    let (pid, group) = (pcb.pid, pcb.thread_group_id());
    if !is_process(pid, group) || SAID.fetch_add(1, Ordering::Relaxed) >= MOST {
        return;
    }
    let current = crate::process::current_pid();
    let other =
        current.filter(|&c| c != pid).and_then(|c| PROCESS_TABLE.try_find_by_pid(c).flatten());
    let current_group = other.as_ref().map_or(0, |o| o.thread_group_id());
    let who = by(pid, group, current, current_group);
    // Never wait on a name: this runs on the exit path, fault handlers too.
    let Some(name) = pcb.name.try_lock() else {
        return;
    };
    if super::end_rule::told(name.as_str(), status, by_signal) {
        return;
    }
    let other_name = other
        .as_ref()
        .and_then(|o| o.name.try_lock().map(|n| alloc::string::String::from(n.as_str())));
    let text =
        line(name.as_str(), pid, status, by_signal, who, other_name.as_deref().unwrap_or(""));
    drop(name);
    crate::sys::serial::println(text.as_bytes());
}
