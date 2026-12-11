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

//! SME whole-state moves (asm/sme.S), once `sme_open::open` has let EL1
//! use SME. `save` stores what the SVCR says is live into an area
//! of `SmeLayout` and leaves streaming mode and ZA off, so the FP/SIMD save
//! that follows is legal; `restore` undoes it.

use core::arch::asm;

use super::sme_layout::{parts, SmeLayout};

extern "C" {
    fn aarch64_sme_store_zp(at: *mut u8);
    fn aarch64_sme_load_zp(at: *const u8);
    fn aarch64_sme_store_za(at: *mut u8);
    fn aarch64_sme_load_za(at: *const u8);
    fn aarch64_sme_store_zt0(at: *mut u8);
    fn aarch64_sme_load_zt0(at: *const u8);
    fn aarch64_sme_svcr_read() -> u64;
    fn aarch64_sme_svcr_write(svcr: u64);
}

/// The SVCR: bit 0 streaming mode, bit 1 ZA on.
///
/// # Safety
/// SME is open at EL1 (`open`).
pub unsafe fn svcr() -> u64 {
    // SAFETY: reading SVCR changes nothing; SME is open (this fn contract).
    unsafe { aarch64_sme_svcr_read() }
}

/// Enter the modes `svcr` names (bit 0 streaming, bit 1 ZA) from neither:
/// entering zeroes what it enters.
///
/// # Safety
/// SME is open, and nothing live is held in streaming state or ZA.
pub unsafe fn enter(svcr: u64) {
    // SAFETY: writing SVCR changes only the two modes (this fn contract
    // says nothing live is in them); SME is open.
    unsafe { aarch64_sme_svcr_write(svcr & 0b11) }
}

/// What `save` read on the way: the SVCR, and the FPSR, which leaving
/// streaming mode resets and the FP/SIMD save after it would miss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub svcr: u64,
    pub fpsr: u64,
}

/// Store the live parts into `area`, then turn streaming mode and ZA off.
///
/// # Safety
/// SME is open; `area` is `layout.size()` bytes, 16-aligned, and `layout`
/// has the SVL `open` granted.
pub unsafe fn save(area: *mut u8, layout: &SmeLayout) -> Saved {
    // SAFETY: SME is open; each store writes inside the area at its own
    // part offset, which `layout` keeps within `layout.size()`, and runs
    // only with the SVCR bit it needs set.
    unsafe {
        let svcr = aarch64_sme_svcr_read();
        let fpsr: u64;
        asm!("mrs {}, S3_3_C4_C4_1", out(reg) fpsr, options(nomem, nostack));
        let p = parts(svcr, layout);
        if p.z_and_p {
            aarch64_sme_store_zp(area.add(layout.z()));
        }
        if p.za {
            aarch64_sme_store_za(area.add(layout.za()));
        }
        if p.zt0 {
            aarch64_sme_store_zt0(area.add(layout.zt0()));
        }
        aarch64_sme_svcr_write(0);
        Saved { svcr, fpsr }
    }
}

/// Turn on what `saved.svcr` says, load those parts from `area`, then put
/// the FPSR back. Runs after the FP/SIMD restore, whose Q registers the Z
/// registers overlay.
///
/// # Safety
/// As `save`, with `area` holding what the `save` that returned `saved`
/// stored.
pub unsafe fn restore(area: *const u8, layout: &SmeLayout, saved: Saved) {
    let p = parts(saved.svcr, layout);
    // SAFETY: SME is open; the SVCR write turns on exactly the modes the
    // loads below need, and each reads inside the area at its own offset.
    unsafe {
        aarch64_sme_svcr_write(saved.svcr & 0b11);
        if p.z_and_p {
            aarch64_sme_load_zp(area.add(layout.z()));
        }
        if p.za {
            aarch64_sme_load_za(area.add(layout.za()));
        }
        if p.zt0 {
            aarch64_sme_load_zt0(area.add(layout.zt0()));
        }
        if p.z_and_p {
            asm!("msr S3_3_C4_C4_1, {}", in(reg) saved.fpsr, options(nomem, nostack));
        }
    }
}
