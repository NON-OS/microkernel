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

//! Device tree parsing at boot: checks the blob at x0, then fills `BootInfo`
//! step by step (ACPI, memory, devices, PSCI, CPUs, idle states, reserved
//! ranges) and stops at the first step that refuses the tree.

mod acpi;
mod announce;
mod describe;
mod devices;
use crate::arch::common::boot_seed as entropy;
mod gic;
mod idle;
mod memory;
mod outcome;
mod platform;
mod processors;
mod psci;
mod reserved;
mod reserved_dma;

use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::mmu::pointer::ram;
use crate::arch::fdt::Fdt;

use describe::describe;
pub use outcome::Outcome;

pub fn populate(dtb_ptr: u64, info: &mut BootInfo) -> Outcome {
    if dtb_ptr == 0 {
        return Outcome::NoTree;
    }
    let Some(blob) = ram::<u8>(dtb_ptr) else {
        return Outcome::Broken(b"the device tree lies past the direct map");
    };
    // The parser borrows the blob; it ends with this block, before the
    // seed is erased from the blob below.
    let (steps, seed) = {
        // SAFETY: x0 is the physical address the loader left the blob at, zero
        // was turned away above, and `ram` reaches it. A pointer to nothing
        // takes an external abort, which the vectors already installed report.
        let fdt = match unsafe { Fdt::from_ptr(blob) } {
            Ok(f) => f,
            Err(e) => return Outcome::Broken(describe(e)),
        };
        info.dtb_base = dtb_ptr;
        info.dtb_size = fdt.header.totalsize as u64;
        announce::model(&fdt);
        let steps = acpi::populate(&fdt)
            .and_then(|()| memory::populate(&fdt, info))
            .and_then(|()| devices::populate(&fdt, info))
            .and_then(|()| platform::populate(&fdt))
            .and_then(|()| psci::populate(&fdt))
            .and_then(|()| processors::populate(&fdt, info))
            .and_then(|()| idle::populate(&fdt))
            .and_then(|()| reserved::populate(&fdt, info))
            .and_then(|()| reserved_dma::populate(&fdt));
        let seed = entropy::keep(&fdt, blob as u64);
        (steps, seed)
    };
    if let Some(at) = seed {
        // SAFETY: the block of the parser ended above, `at` from this blob.
        unsafe { entropy::erase(blob, at) };
    }
    match steps {
        Ok(()) => Outcome::Parsed,
        Err(reason) => Outcome::Broken(reason),
    }
}
