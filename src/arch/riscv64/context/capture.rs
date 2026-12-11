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

//! `save_user_frame`: copies a U-mode trap frame registers, `sepc` and
//! `sstatus` into the saved user context of the current process.

use core::sync::atomic::Ordering;

use crate::arch::riscv64::interrupts::frame::TrapFrame;
use crate::process::core::{CURRENT_PID, PROCESS_TABLE};

use super::types::SavedUser;

mod gprs;

pub fn save_user_frame(frame: &TrapFrame) {
    let pid = CURRENT_PID.load(Ordering::Acquire);
    if pid == 0 {
        return;
    }
    let pcb = match PROCESS_TABLE.find_by_pid(pid) {
        Some(p) => p,
        None => return,
    };
    let kstack = pcb.kernel_stack_top.load(Ordering::Acquire);
    let mut saved = SavedUser::zeroed();
    gprs::copy(&mut saved, frame);
    saved.sepc = frame.sepc as u64;
    saved.sstatus = frame.sstatus as u64;
    saved.kernel_sp = kstack;
    *pcb.saved_user_context.lock() = Some(saved);
}
