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

use core::ptr;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::x86_64::acpi::error::{AcpiError, AcpiResult};
use crate::arch::x86_64::acpi::tables::rsdp::{self, Rsdp, RsdpExtended};

static RSDP_OVERRIDE: AtomicU64 = AtomicU64::new(0);

pub fn set_rsdp_address(phys: u64) {
    RSDP_OVERRIDE.store(phys, Ordering::SeqCst);
}

pub fn find_rsdp() -> AcpiResult<RsdpExtended> {
    let hinted = RSDP_OVERRIDE.load(Ordering::Relaxed);
    if hinted != 0 {
        if let Some(rsdp) = read_rsdp_at(hinted as usize) {
            return Ok(rsdp);
        }
    }

    // Legacy BIOS search. Low memory is reached through the direct map: the
    // physical addresses are not mapped at their own value once the kernel
    // runs on its own page tables.
    let Some(ebda_ptr) = super::phys::directmap(rsdp::EBDA_PTR_ADDR as u64) else {
        return Err(AcpiError::RsdpNotFound);
    };
    // SAFETY: 0x40E, the EBDA pointer of the BIOS data area, is low memory the
    // direct map holds; the u16 there is aligned. The search below reads
    // only through the direct map, one candidate at a time.
    unsafe {
        let ebda_segment = ptr::read_volatile(ebda_ptr as *const u16);
        if ebda_segment != 0 {
            let ebda_start = (ebda_segment as usize) << 4;
            if let Some(rsdp) = search_rsdp_range(ebda_start, 1024) {
                return Ok(rsdp);
            }
        }
    }

    if let Some(rsdp) = search_rsdp_range(rsdp::BIOS_ROM_START, rsdp::BIOS_ROM_SIZE) {
        return Ok(rsdp);
    }

    Err(AcpiError::RsdpNotFound)
}

fn read_rsdp_at(addr: usize) -> Option<RsdpExtended> {
    if addr == 0 {
        return None;
    }
    let addr = super::phys::directmap(addr as u64)? as usize;
    // SAFETY: `addr` is the direct map view of the RSDP hint of the loader; the
    // the 20 bytes of RSDP, and the extension 36 when the revision says it has
    // one, lie in the RAM or firmware memory the direct map covers. The
    // packed structs have alignment 1.
    unsafe {
        let ptr = addr as *const Rsdp;
        let sig = ptr::read_volatile(&(*ptr).signature);
        if sig != rsdp::RSDP_SIGNATURE {
            return None;
        }
        let base = ptr::read_volatile(ptr);
        if !base.validate_checksum() {
            return None;
        }
        if base.is_acpi2() {
            let ext_ptr = addr as *const RsdpExtended;
            let ext = ptr::read_volatile(ext_ptr);
            if ext.validate_extended_checksum() {
                return Some(ext);
            }
            // A v2 RSDP whose extended checksum is wrong still has a valid
            // v1 part: use the RSDT rather than no tables at all.
            Some(RsdpExtended::from_rsdp(base))
        } else {
            Some(RsdpExtended::from_rsdp(base))
        }
    }
}

fn search_rsdp_range(start: usize, length: usize) -> Option<RsdpExtended> {
    for phys in (start..start + length).step_by(rsdp::RSDP_ALIGNMENT) {
        let addr = super::phys::directmap(phys as u64)? as usize;
        // SAFETY: a 16-byte-aligned candidate in the EBDA or the BIOS ROM
        // area, low memory the direct map holds; at most 36 bytes are read
        // from it, all within that area. The packed structs have alignment 1.
        unsafe {
            let ptr = addr as *const Rsdp;
            let sig = ptr::read_volatile(&(*ptr).signature);

            if sig == rsdp::RSDP_SIGNATURE {
                let rsdp = ptr::read_volatile(ptr);

                if !rsdp.validate_checksum() {
                    continue;
                }

                if rsdp.is_acpi2() {
                    let ext_ptr = addr as *const RsdpExtended;
                    let ext_rsdp = ptr::read_volatile(ext_ptr);

                    if ext_rsdp.validate_extended_checksum() {
                        return Some(ext_rsdp);
                    }
                    return Some(RsdpExtended::from_rsdp(rsdp));
                } else {
                    return Some(RsdpExtended::from_rsdp(rsdp));
                }
            }
        }
    }
    None
}
