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

//! The MADT, found through the XSDT (or the RSDT on an ACPI 1.0 machine)
//! the RSDP names. The tables lie where the firmware put them, identity
//! mapped while boot services run, and are read as plain memory. Entry
//! pointers sit at offset 36 of the XSDT, which is only 4-byte aligned, so
//! each is read unaligned; a table whose length is below its header, or
//! past the ceiling, names no entry.

use super::tables::AcpiSdtHeader;
use crate::hardware::types::RsdpDescriptor;

const MADT_SIGNATURE: &[u8; 4] = b"APIC";
const HEADER_LEN: usize = 36;
/// The most entries an XSDT or RSDT is read for.
const ENTRIES_MAX: usize = 256;

pub fn find_madt_table(rsdp_address: u64) -> u64 {
    if rsdp_address == 0 {
        return 0;
    }
    // SAFETY: a non-zero RSDP address is the one discover_acpi_rsdp took
    // from the configuration table of the firmware and checked; it is identity
    // mapped while boot services run, and RsdpDescriptor is packed, so the
    // read has no alignment to meet.
    let rsdp = unsafe { core::ptr::read_unaligned(rsdp_address as *const RsdpDescriptor) };
    let (xsdt, rsdt) = (rsdp.xsdt_address, rsdp.rsdt_address);
    if rsdp.revision >= 2 && xsdt != 0 {
        return find_in(xsdt, 8);
    }
    if rsdt != 0 {
        return find_in(u64::from(rsdt), 4);
    }
    0
}

/// The first MADT among the table at `sdt` entries, each `width` bytes.
fn find_in(sdt: u64, width: usize) -> u64 {
    // SAFETY: `sdt` is the XSDT or RSDT address the RSDP names of the firmware,
    // identity mapped while boot services run; the header is packed.
    let hdr = unsafe { core::ptr::read_unaligned(sdt as *const AcpiSdtHeader) };
    let Some(body) = (hdr.length as usize).checked_sub(HEADER_LEN) else { return 0 };
    let entries = (body / width).min(ENTRIES_MAX);
    for i in 0..entries {
        let at = sdt + (HEADER_LEN + i * width) as u64;
        // SAFETY: entry `i` lies inside the length of the table, which the
        // firmware laid out in mapped memory; read unaligned, as offset 36
        // is only 4-byte aligned.
        let addr = unsafe {
            if width == 8 {
                core::ptr::read_unaligned(at as *const u64)
            } else {
                u64::from(core::ptr::read_unaligned(at as *const u32))
            }
        };
        if addr != 0 && table_matches(addr) {
            return addr;
        }
    }
    0
}

fn table_matches(addr: u64) -> bool {
    // SAFETY: `addr` is an entry of the firmware XSDT or RSDT, a table it
    // laid out in identity-mapped memory; AcpiSdtHeader is packed (align 1),
    // and validate, given the header in place, reads no further than the
    // length it gives.
    unsafe {
        let hdr = &*(addr as *const AcpiSdtHeader);
        &hdr.signature == MADT_SIGNATURE && hdr.validate()
    }
}
