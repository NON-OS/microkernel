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

//! Turning what the device tree said into the neutral handoff fields.

use super::super::cpu::CpuTopology;
use super::super::measurement::Measurement;
use super::super::memory::MemoryHandoff;
use super::super::timing::TimingHandoff;
use crate::arch::aarch64::boot::info::{BootInfo, MemoryType};
use crate::boot::handoff::BootHandoffV1;

pub(super) fn memory(info: &BootInfo) -> MemoryHandoff {
    let largest_usable_bytes = info
        .memory_map()
        .iter()
        .filter(|r| r.region_type == MemoryType::Available)
        .map(|r| r.size)
        .max()
        .unwrap_or(info.ram_size);

    MemoryHandoff {
        // Nothing walks this pointer blind: the only code that reads the
        // aarch64 memory map goes through the arch downcast, which hands it the
        // typed `BootInfo`. The pointer and count are here so a diagnostic dump
        // can report where the map came from.
        map_ptr: info.memory_map().as_ptr() as u64,
        map_entries: info.memory_map().len() as u32,
        largest_usable_bytes,
    }
}

pub(super) fn cpus(info: &BootInfo) -> CpuTopology {
    CpuTopology { boot_cpu_id: 0, cpu_count: info.cpu_count }
}

pub(super) fn timing(loader: Option<&BootHandoffV1>) -> TimingHandoff {
    // CNTFRQ_EL0 is the generic timer's tick rate, and the clock needs it to
    // turn a counter delta into milliseconds. Leaving it unset stops the clock
    // advancing at all, which does not fail loudly: anything waiting on elapsed
    // time waits forever, and the boot simply stops making progress.
    //
    // Zero means firmware never told the part its own frequency and there is
    // nothing to infer from, so `None` stays the honest answer there.
    let hz = crate::arch::aarch64::timer::frequency();
    // The wall clock: the device tree carries none, and the RTC it names is
    // not always the kernel's. edk2 keeps the PL031 for its own runtime
    // services and leaves it out of the tree it hands over, so a boot from
    // UEFI has no RTC to read. A NONOS loader read UEFI's clock before it
    // left and put it in the handoff; zero, with no loader or a loader that
    // could not read it, leaves clock::init to the RTC as before.
    let unix_epoch_ms = loader.map_or(0, |h| h.timing.unix_epoch_ms);
    TimingHandoff { fixed_freq_hz: (hz > 0).then_some(hz), unix_epoch_ms }
}

pub(super) fn measurement(loader: Option<&BootHandoffV1>) -> Measurement {
    // What a NONOS loader verified, as its handoff says; with none (QEMU's
    // -kernel, U-Boot) nothing verified a signature, and claiming otherwise
    // would put a measurement in the security log that never happened.
    Measurement {
        secure_boot: loader.is_some_and(|h| h.secure_boot_enabled()),
        kernel_signature_verified: loader.is_some_and(|h| h.kernel_verified()),
    }
}
