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

//! Boot CPU bring-up in order: console, CPU, roster, per-CPU block, vectors,
//! security features, the 4 KiB granule check and the MMU; then the GIC,
//! timer and secondary CPUs, with interrupts unmasked last.

use super::info::BootInfo;
use crate::arch::aarch64::{cpu, exceptions, interrupt_controller, mmu, security, uart};

pub fn init(boot_info: &BootInfo) {
    // Under a NONOS loader only a UART the tree names is driven: the virt
    // guess stops an Apple core at its first write (entry.rs).
    if super::console_rule::drives_console(boot_info.uart_named, super::loader::taken().is_some()) {
        if let Err(reason) = uart::init_uart(&boot_info.uart) {
            super::refuse(b"console", reason.as_bytes());
        }
    }
    cpu::init_cpu();
    // Latch the CPU list before anything asks which CPU it is running on. The
    // GIC does, one call below, and its answer decides which redistributor
    // this core talks to. This is the boot CPU, before any secondary starts.
    super::multicore::roster::populate(&boot_info.cpu_affinities[..boot_info.cpu_affinity_count]);
    super::platform_windows::publish(boot_info);
    // The keys below go into this CPU per-CPU block, so it is named first.
    cpu::percpu::install_here();
    exceptions::install_vbar_el1();
    security::init_all();
    security::pac::bind_this_cpu();
    security::report();
    check_granule();
    mmu::init_mmu(boot_info);
}

/// The tables of the kernel use the 4 KiB granule and nothing else. A core
/// without it would fault the first table walk with no console line to say
/// why, so the granules are named on every boot, and a core that lacks 4 KiB
/// stops here. The cores of Apple are expected to keep it, for the 4 KiB of Rosetta
/// processes; this line is where a first boot on a new one says so.
fn check_granule() {
    let g = mmu::granules();
    crate::sys::serial::Line::new()
        .str(b"[MMU] granules 4K=")
        .dec(g.g4k.into())
        .str(b" 16K=")
        .dec(g.g16k.into())
        .str(b" 64K=")
        .dec(g.g64k.into())
        .str(b" mmfr0=")
        .hex(g.mmfr0)
        .end();
    if !g.g4k {
        super::refuse(b"mmu", b"no 4 KiB translation granule (ID_AA64MMFR0_EL1.TGran4)");
    }
}

/// The rest of bring-up, wherever the kernel runs after the MMU is on: the
/// GIC, the timer, the other CPUs, then interrupts.
pub(super) fn bring_up(boot_info: &BootInfo) {
    if let Err(reason) = interrupt_controller::bring_up::bring_up(boot_info) {
        super::refuse(b"interrupt controller", reason.as_bytes());
    }
    super::start_clock::start_clock(boot_info);
    crate::arch::aarch64::apple::power_report::say(&boot_info.power);
    if super::multicore::roster::len() > 1 {
        super::multicore::start_secondary_cpus(boot_info);
    }

    // Firmware hands the kernel a CPU with DAIF masked and `_start` keeps it
    // that way, so nothing is delivered until this point. It goes last, once the
    // vectors are installed and the GIC and timer can say who is asking:
    // unmasking earlier means the first interrupt arrives before anything can
    // handle it.
    //
    // x86_64 does the same thing with `sti` inside its own early setup, which
    // this path does not share. Without it the timer never ticks, the clock
    // never advances, and anything waiting on elapsed time waits forever with
    // the machine idle and no sign of what is wrong.
    cpu::enable_interrupts();
}
