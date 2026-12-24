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

//! Locating and safely copying the AML bytecode blocks out of firmware tables.

use alloc::vec::Vec;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};

use super::block_len::{aml_len, why, HEADER as SDT_HEADER_LEN};

use crate::arch::x86_64::acpi::parser::phys::directmap;
use crate::arch::x86_64::acpi::parser::state::TABLES;
use crate::arch::x86_64::acpi::tables::SdtHeader;

/// Set once the blocks have been read the first time, at boot, so a block
/// that is not read is said once, not on every later scan.
static SAID: AtomicBool = AtomicBool::new(false);

/// Whether the last read of the blocks found a DSDT it could copy.
static DSDT_READ: AtomicBool = AtomicBool::new(false);

/// Whether the DSDT read at boot: false when the FADT names none, or names
/// one that is not mapped or whose length is implausible (`copy_aml_block`).
pub fn dsdt_read() -> bool {
    DSDT_READ.load(Ordering::Relaxed)
}

/// Return the DSDT AML bytecode as an owned copy.
///
/// The DSDT is not present in the XSDT-derived table registry; its physical
/// address lives in the FADT, which the parser decoded within its own length
/// with X_DSDT preferred over the 32-bit DSDT field when nonzero.
///
/// Returns `None` on any failure (missing FADT, unmapped physical address,
/// implausible length), and says which once when `say`. Never panics.
fn dsdt(say: bool) -> Option<Vec<u8>> {
    let dsdt_phys = { TABLES.read().as_ref()?.data.fadt?.dsdt };
    if dsdt_phys == 0 {
        return None;
    }

    copy_aml_block(dsdt_phys, b"DSDT", say)
}

/// Copy the AML payload of an SDT located at `phys`.
///
/// Reads the 36-byte SDT header, validates the declared length, and copies the
/// `length - 36` bytes of AML that follow. Returns `None` if the physical
/// address does not map, if the length is smaller than a header, or if the
/// length exceeds `MAX_AML_LEN` (`block_len`), and says which, once.
fn copy_aml_block(phys: u64, name: &[u8; 4], say: bool) -> Option<Vec<u8>> {
    let name = core::str::from_utf8(name).unwrap_or("????");
    let Some(virt) = directmap(phys) else {
        if say {
            crate::log_warn!("[ACPI] {} (firmware device code) not read: it is not mapped", name);
        }
        return None;
    };

    // SAFETY: `virt` is a direct-map address for a firmware ACPI table, and
    // only its fixed 36-byte header is read, by value; the parser validated
    // earlier that a table exists at this physical address.
    let header = unsafe { ptr::read_volatile(virt as *const SdtHeader) };
    let aml_len = match aml_len(header.length) {
        Ok(n) => n,
        Err(r) => {
            if say {
                crate::log_warn!("[ACPI] {} (firmware device code) not read: {}", name, why(r));
            }
            return None;
        }
    };

    let aml_start = virt.checked_add(SDT_HEADER_LEN as u64)?;

    let mut buf = Vec::new();
    buf.try_reserve_exact(aml_len).ok()?;

    // SAFETY: The header's length field was bounds-checked above, so the mapped
    // table spans at least `SDT_HEADER_LEN + aml_len` bytes starting at `virt`.
    // The source and destination do not overlap; `buf` was reserved for exactly
    // `aml_len` bytes and its length is set only after the copy completes.
    unsafe {
        ptr::copy_nonoverlapping(aml_start as *const u8, buf.as_mut_ptr(), aml_len);
        buf.set_len(aml_len);
    }

    Some(buf)
}

/// Collect the AML blocks this extractor reaches: the DSDT, then every SSDT
/// the root table pointed at, in root-table order. A block whose address
/// does not map or whose declared length is implausible is left out.
pub fn aml_blocks() -> Vec<Vec<u8>> {
    let say = !SAID.swap(true, Ordering::Relaxed);
    let mut blocks = Vec::new();
    let dsdt = dsdt(say);
    DSDT_READ.store(dsdt.is_some(), Ordering::Relaxed);
    if let Some(dsdt) = dsdt {
        blocks.push(dsdt);
    }
    // Every SSDT the root table pointed at. The parser records their physical
    // addresses in full (the signature-keyed map cannot, since SSDTs collide),
    // so a touchpad described in a secondary SSDT is reachable too. Copy the
    // addresses out under the lock, then map each without holding it.
    let ssdt_phys = match TABLES.read().as_ref() {
        Some(reg) => reg.ssdt_addresses.clone(),
        None => Vec::new(),
    };
    for phys in ssdt_phys {
        if let Some(ssdt) = copy_aml_block(phys, b"SSDT", say) {
            blocks.push(ssdt);
        }
    }
    blocks
}
