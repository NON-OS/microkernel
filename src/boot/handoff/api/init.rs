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

//! `init_handoff`: accepts the loader `BootHandoffV1` only if its
//! magic, version, size, physical pointers, content and DMA record checks hold, then
//! stores it once; `plausible` screens the raw pointer first.

use core::mem::size_of;

use super::super::types::dma_rule::{check, DmaVerdict};
use super::super::types::{flags, BootHandoffV1, HANDOFF_MAGIC, HANDOFF_VERSION};
use super::error::HandoffError;
use super::query::BOOT_HANDOFF;
use super::security::validate_security;

// Embedded raw-phys pointers (fb, mmap, ACPI RSDP) still travel as
// physical addresses on x86_64; the kernel resolves them through
// the directmap. The 48-bit ceiling is a sanity guard against a
// truncated or wildly bogus value.
const MAX_PHYS_PTR: u64 = 0x0000_FFFF_FFFF_FFFF;
const HANDOFF_ALIGNMENT: u64 = 8;

// The handoff struct pointer itself is a canonical virtual address
// in the new kernel address space. Bootloader passes
// DIRECTMAP_BASE + handoff_phys so the read survives once PML4[0]
// is torn down.
fn is_canonical(addr: u64) -> bool {
    let upper = addr >> 47;
    upper == 0 || upper == 0x1FFFF
}

/// Whether `ptr` could point at a handoff: non-null, aligned for one and
/// canonical. What it points at is the word of the loader, checked by
/// init_handoff magic and version.
pub fn plausible(ptr: u64) -> bool {
    ptr != 0 && ptr % HANDOFF_ALIGNMENT == 0 && is_canonical(ptr)
}

pub unsafe fn init_handoff(ptr: u64) -> Result<&'static BootHandoffV1, HandoffError> {
    if !plausible(ptr) {
        return Err(HandoffError::NullPointer);
    }

    // SAFETY: plausible (non-null, aligned, canonical), and this fn
    // caller passes the handoff address of the loader, mapped for the kernel
    // life; magic and version are checked before anything else is trusted.
    let handoff = unsafe { &*(ptr as *const BootHandoffV1) };

    if handoff.magic != HANDOFF_MAGIC {
        return Err(HandoffError::InvalidMagic);
    }

    if handoff.version != HANDOFF_VERSION {
        return Err(HandoffError::VersionMismatch {
            expected: HANDOFF_VERSION,
            got: handoff.version,
        });
    }

    let expected_size = size_of::<BootHandoffV1>() as u16;
    if handoff.size != expected_size {
        return Err(HandoffError::SizeMismatch { expected: expected_size, got: handoff.size });
    }

    validate_pointers(handoff)?;
    validate_security(handoff)?;
    validate_dma(handoff)?;

    if BOOT_HANDOFF.get().is_some() {
        return Err(HandoffError::AlreadyInitialized);
    }

    BOOT_HANDOFF.call_once(|| handoff);
    Ok(handoff)
}

fn validate_pointers(handoff: &BootHandoffV1) -> Result<(), HandoffError> {
    if handoff.has_flag(flags::FB_AVAILABLE) && handoff.fb.ptr > MAX_PHYS_PTR {
        return Err(HandoffError::InvalidData);
    }
    if handoff.mmap.ptr != 0 && handoff.mmap.ptr > MAX_PHYS_PTR {
        return Err(HandoffError::InvalidData);
    }
    if handoff.has_flag(flags::ACPI_AVAILABLE) && handoff.acpi.rsdp > MAX_PHYS_PTR {
        return Err(HandoffError::InvalidData);
    }
    Ok(())
}

/// The DMA record, whole, before anything reads it (types/dma_rule.rs).
fn validate_dma(handoff: &BootHandoffV1) -> Result<(), HandoffError> {
    let fb = handoff.framebuffer().map(|f| (f.ptr, f.size));
    let present = handoff.has_flag(flags::DMA_HANDOFF);
    let hardened = handoff.has_flag(flags::PROFILE_HARDENED);
    match check(present, &handoff.dma, fb, hardened, super::chipset::chipset_bridge) {
        DmaVerdict::Refused(refusal) => Err(HandoffError::DmaRecord { refusal }),
        DmaVerdict::Absent | DmaVerdict::Accepted(_) => Ok(()),
    }
}
