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

//! Taking the handoff while the MMU is off and physical addresses are what the
//! CPU reads: copied into the memory of the kernel, which moves with it to the
//! high half, where the page of the loader would not be mapped.

use core::mem::{offset_of, size_of};

use core::sync::atomic::{AtomicBool, Ordering};

use super::place::placed;
use crate::arch::aarch64::boot::info::BootInfo;
use crate::boot::handoff::{BootHandoffV1, RngSeed, HANDOFF_MAGIC, HANDOFF_VERSION};

/// The copy, written once by the boot CPU with the MMU off, where every
/// access is Device memory and an Apple core refuses the atomic
/// read-modify-write a `Once` takes: a plain write, then `TAKEN` stored.
static mut COPY: Option<BootHandoffV1> = None;
static TAKEN: AtomicBool = AtomicBool::new(false);

/// Copy the handoff at `phys`, or do nothing for zero. A non-zero x1 that is
/// not a whole, current NONOS handoff refuses the boot: a loader said it
/// verified this kernel, and what it handed over cannot be read as that.
pub(in crate::arch::aarch64::boot) fn take(
    phys: u64,
    info: &BootInfo,
) -> Result<(), &'static [u8]> {
    if phys == 0 {
        return Ok(());
    }
    let len = size_of::<BootHandoffV1>() as u64;
    let regions = info.memory_map().iter().map(|r| (r.base, r.size));
    if !placed(regions, phys, len) {
        return Err(b"the handoff lies outside RAM or is misaligned");
    }
    let Some(at) = crate::arch::aarch64::mmu::pointer::ram::<BootHandoffV1>(phys) else {
        return Err(b"the handoff lies past the direct map");
    };
    // SAFETY: the MMU is off, so `at` is `phys` itself (`ram`), and
    // `[phys, phys + len)` is RAM the tree names (`placed`). The loader
    // cleaned it to the point of coherency before the jump (arm64 boot
    // protocol), so the uncached read sees what it wrote.
    let handoff = unsafe { core::ptr::read_volatile(at) };
    if handoff.magic != HANDOFF_MAGIC {
        return Err(b"x1 holds no NONOS loader handoff");
    }
    if handoff.version != HANDOFF_VERSION || u64::from(handoff.size) != len {
        return Err(b"the handoff is another version or size than this kernel's");
    }
    let fb = handoff.fb;
    // SAFETY: the boot CPU alone, before any other starts; `taken` reads
    // the slot only once TAKEN says it is written.
    unsafe { *core::ptr::addr_of_mut!(COPY) = Some(handoff) };
    TAKEN.store(true, Ordering::Release);
    // A MacBook shows no UART: the console goes to the panel too (panel.rs).
    crate::arch::aarch64::boot::panel::start(&fb);
    wipe_source_seed(at);
    Ok(())
}

/// Zero the seed in the record of the loader now the copy holds it. The copy
/// seed is wiped once the CSPRNG has it (`boot::handoff::wipe_boot_seed`),
/// but the page of the loader stays reserved for the life of the system, and its
/// seed with it otherwise.
fn wipe_source_seed(at: *mut BootHandoffV1) {
    let seed = offset_of!(BootHandoffV1, rng) + offset_of!(RngSeed, seed32);
    for i in seed..seed + 32 {
        // SAFETY: as the read in `take`: `at` is the whole handoff, RAM the
        // tree names, with the MMU off, so the write goes to memory, where
        // the page of the loader is; `i` lies inside the seed field of the handoff.
        unsafe { core::ptr::write_volatile(at.cast::<u8>().add(i), 0) };
    }
}

/// The handoff taken at entry, if a NONOS loader left one.
pub(in crate::arch::aarch64::boot) fn taken() -> Option<&'static BootHandoffV1> {
    if !TAKEN.load(Ordering::Acquire) {
        return None;
    }
    // SAFETY: written once in `take` before TAKEN, never again.
    unsafe { (*core::ptr::addr_of!(COPY)).as_ref() }
}
