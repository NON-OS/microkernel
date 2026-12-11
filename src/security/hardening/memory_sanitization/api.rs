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

//! The sanitization entry points: `init`, which draws the stack canary and
//! sets the standard level, `sanitize_process_memory`, which wipes the code
//! and VMA ranges of a process through its address space and the directmap,
//! and the level setter and getter.

use super::canary::init_stack_canary;
use super::state::{INITIALIZED, SANITIZATION_LEVEL};
use super::types::SanitizationLevel;
use super::user_range::wipe_user_range;
use core::sync::atomic::Ordering;

pub fn sanitize_process_memory(pid: u64) {
    crate::log::info!("[SANITIZE] Sanitizing memory for process {}", pid);

    // The ranges below are user virtual addresses in the target process, which
    // is not the address space this runs in. They are resolved in the project
    // address space and wiped through the directmap; dereferencing them here
    // would fault, or hit the pages of the caller at the same addresses.
    let Some(asid) = crate::memory::paging::manager::lookup_asid_for_process(pid as u32) else {
        return;
    };

    if let Some(pcb) = crate::process::get_process_table().find_by_pid(pid as u32) {
        let memory = pcb.memory.lock();

        wipe_user_range(asid, memory.code_start.as_u64(), memory.code_end.as_u64());

        for vma in &memory.vmas {
            wipe_user_range(asid, vma.start.as_u64(), vma.end.as_u64());
        }
    }
}

pub fn init() -> Result<(), &'static str> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    crate::log::info!("[SECURITY] Initializing memory sanitization...");

    init_stack_canary()?;

    SANITIZATION_LEVEL.store(SanitizationLevel::Standard as u64, Ordering::SeqCst);

    crate::log::info!("[SECURITY] Memory sanitization initialized");
    crate::log::info!("  Level: {:?}", SanitizationLevel::Standard);
    crate::log::info!("  Stack canary: [initialized]");

    Ok(())
}

pub fn set_level(level: SanitizationLevel) {
    SANITIZATION_LEVEL.store(level as u64, Ordering::SeqCst);
    crate::log::info!("[SECURITY] Sanitization level set to {:?}", level);
}

pub fn get_level() -> SanitizationLevel {
    SanitizationLevel::from_u64(SANITIZATION_LEVEL.load(Ordering::Relaxed))
}
