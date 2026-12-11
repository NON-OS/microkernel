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

//! Per-pid interrupt-saved state: the saved `Context` and FPU state maps,
//! with save, restore, clear and query calls and `init_fpu`.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use spin::RwLock;

use super::types::Pid;
use crate::process::userspace::types::FpuState;

pub static INTERRUPT_SAVED_CONTEXTS: RwLock<BTreeMap<Pid, crate::sched::Context>> =
    RwLock::new(BTreeMap::new());

pub static INTERRUPT_SAVED_FPU_STATES: RwLock<BTreeMap<Pid, Box<FpuState>>> =
    RwLock::new(BTreeMap::new());

pub fn save_interrupt_context(pid: Pid, ctx: crate::sched::Context) {
    INTERRUPT_SAVED_CONTEXTS.write().insert(pid, ctx);
}

pub fn clear_interrupt_context(pid: Pid) {
    INTERRUPT_SAVED_CONTEXTS.write().remove(&pid);
}

/// Into the area of the pid, made once on the heap and reused on every switch.
pub fn save_fpu_state(pid: Pid) {
    INTERRUPT_SAVED_FPU_STATES.write().entry(pid).or_insert_with(FpuState::new).save();
}

/// Straight from the saved area; nothing is copied onto the stack.
pub fn restore_fpu_state(pid: Pid) {
    if let Some(fpu) = INTERRUPT_SAVED_FPU_STATES.read().get(&pid) {
        fpu.restore();
    }
}

pub fn clear_fpu_state(pid: Pid) {
    INTERRUPT_SAVED_FPU_STATES.write().remove(&pid);
}

pub fn has_saved_fpu_state(pid: Pid) -> bool {
    INTERRUPT_SAVED_FPU_STATES.read().contains_key(&pid)
}

pub fn init_fpu() {
    FpuState::init();
}
