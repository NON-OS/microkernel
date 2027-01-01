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

//! A line for each power domain behind the devices of an Apple machine that
//! drivers will need: on, off, or why nothing is known. Each register is read
//! once and none is written, so what iBoot left powered stays as it is.

use core::ptr::read_volatile;

use super::power_state::is_on;
use crate::arch::aarch64::mmu::pointer::device;
use crate::arch::aarch64::mmu::translation::translate_stage1_read;
use crate::arch::fdt::find::power::Power;
use crate::arch::fdt::FdtError;
use crate::sys::{boot_log, serial::Line};

/// The register at `reg`, None where the boot did not map it as it should.
fn read(reg: u64) -> Option<u32> {
    let va = device::<u32>(reg, 0);
    if translate_stage1_read(va as u64).ok() != Some(reg) {
        return None;
    }
    // SAFETY: the tree reader took only an aligned word, `mmu::boot_devices`
    // mapped it as device memory, and the MMU was just asked that it is there.
    Some(unsafe { read_volatile(va) })
}

/// Nothing on a machine whose tree names no domain.
pub fn say(power: &Result<Power, FdtError>) {
    let Ok(power) = power else {
        boot_log::ok("PMGR", "the device tree describes its power domains wrongly");
        return;
    };
    for d in &power.domains[..power.count] {
        let mut line = Line::new();
        line.str(b"[PMGR] ").str(upto_nul(&d.device)).str(b" ").str(upto_nul(&d.name));
        match d.reg.map(read) {
            Some(Some(value)) => {
                line.str(if is_on(value) { b" on " } else { b" off " }).hex(value.into());
            }
            Some(None) => {
                line.str(b" not mapped");
            }
            None => {}
        }
        line.end();
    }
}

fn upto_nul(name: &[u8; 16]) -> &[u8] {
    &name[..name.iter().position(|b| *b == 0).unwrap_or(name.len())]
}
