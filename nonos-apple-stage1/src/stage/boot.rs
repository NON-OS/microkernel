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

//! The first steps of the stage, caching off: the boot arguments, the console,
//! the Apple device tree and the machine it describes, the other cores, and
//! the kernel carried after the stage.

use core::ptr::addr_of;

use super::cores::{boot_mpidr, start_cores};
use super::report::{console, status, stop};
use super::stop::Stop;
use crate::adt::Adt;
use crate::boot_args::{self, BootArgs};
use crate::carry::{self, Carried};
use crate::carry_evidence::Evidence;
use crate::carry_firmware::Firmware;
use crate::fbcon::Console;
use crate::machine::{self, Machine};

extern "C" {
    static __image_end: u8;
}

/// What the first steps found, for the rest of the run.
pub(super) struct Booted {
    pub args: BootArgs,
    pub con: Option<Console<'static>>,
    pub adt: Adt<'static>,
    pub m: Machine,
    /// The end of the image of the stage, bss included.
    pub end: u64,
    pub carried: Carried,
    /// What the stage keeps reading: itself, then all it carries.
    pub kept_end: u64,
    pub evidence: Evidence,
    pub firmware: Firmware,
}

/// `len` bytes of physical memory at `at`, MMU off.
///
/// # Safety
/// `[at, at + len)` must be RAM the stage may read for as long as it runs.
unsafe fn phys(at: u64, len: u64) -> &'static [u8] {
    unsafe { core::slice::from_raw_parts(at as *const u8, len as usize) }
}

pub(super) fn boot(args_at: u64, base: u64) -> Booted {
    // SAFETY: iBoot hands over the boot arguments at x0 in RAM, and the
    // structure is at least this long whatever its revision.
    let raw = unsafe { phys(args_at, boot_args::HEADER_LEN as u64) };
    let Ok(args) = boot_args::parse(raw) else { stop(&mut None, Stop::BadBootArgs) };
    let mut con = console(&args);
    if let Some(c) = &mut con {
        c.write(b"NONOS first stage for Apple silicon\n\n");
    }
    // SAFETY: `parse` checked the tree lies inside the RAM the arguments
    // describe.
    let tree = unsafe { phys(args.devtree, args.devtree_size) };
    let Ok(adt) = Adt::new(tree) else { stop(&mut con, Stop::BadAdt) };
    crate::kernel_tree_wdt::disarm(&adt);
    let Ok(mut m) = machine::read(&adt) else { stop(&mut con, Stop::BadMachine) };
    status(1);
    if let Some(c) = &mut con {
        c.write(b"SoC t");
        c.hex(u64::from(m.chip));
        c.write(b", RAM ");
        c.hex(m.dram_base);
        c.write(b" + ");
        c.dec(m.dram_size >> 20);
        c.write(b" MiB, AIC");
        c.dec(u64::from(m.aic.revision));
        c.write(b" at ");
        c.hex(m.aic.base);
        c.write(b", ");
        c.dec(m.cpu_count as u64);
        c.write(b" cores\n");
        crate::survey::say(c, &args, &adt);
        crate::survey::darts(c, &m.darts);
    }
    let (started, up) = start_cores(&mut m, base);
    status(2);
    if let Some(c) = &mut con {
        c.write(b"cores started ");
        c.dec(started);
        c.write(b", checked in ");
        c.dec(up);
        c.write(b", booting core MPIDR ");
        c.hex(boot_mpidr());
        c.write(b"\n");
        super::regs::say(c);
    }
    super::regs::sprr_off(&mut con);
    // The symbol of the linker for the end of the image, bss included.
    let end = addr_of!(__image_end) as u64;
    // The kernel the stage carries, right after it in what iBoot loaded.
    // SAFETY: iBoot loaded at least the room of the header past the stage when
    // it carries a kernel, and RAM goes on past the stage when it does not.
    let header = unsafe { &*(end as *const [u8; carry::HEADER_LEN as usize]) };
    let carried = match carry::find(end, header, args.top_of_kernel_data) {
        Ok(c) => c,
        Err(_) => stop(&mut con, Stop::BadCarry),
    };
    // What the stage keeps reading: itself, the kernel, the evidence and the
    // firmware after.
    let Ok(evidence) = super::evidence::find(carried, end, args.top_of_kernel_data) else {
        stop(&mut con, Stop::BadCarry)
    };
    let firmware = super::evidence::firmware(carried, &evidence, args.top_of_kernel_data);
    let kept_end = firmware.end;
    Booted { args, con, adt, m, end, carried, kept_end, evidence, firmware }
}
