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

//! The event log of each unit: one page of 16-byte events the unit appends at
//! its tail and the kernel consumes from its head (spec 48882, 2.5).

use core::sync::atomic::{AtomicU64, Ordering};

use super::control::{CONTROL, EVENT_LOG_EN};
use super::error::AmdViError;
use super::mmio::Unit;
use super::regs;
use crate::arch::x86_64::acpi::parser::other::ivrs_walk::MAX_AMD_IOMMUS;
use crate::arch::x86_64::iommu::tables::frame::allocate_table;
use crate::arch::x86_64::iommu::tables::view::Frame;

const NONE: AtomicU64 = AtomicU64::new(0);

/// The event log page of each unit, zero before bring-up.
pub(super) static LOGS: [AtomicU64; MAX_AMD_IOMMUS] = [NONE; MAX_AMD_IOMMUS];

/// Point the unit at a fresh event log with head and tail at zero before
/// EVENT_LOG_EN, so the first entry of the unit and the first read meet of the kernel.
///
/// # Safety
/// The unit must be stopped.
pub(super) unsafe fn attach_log(index: usize, unit: &Unit) -> Result<(), AmdViError> {
    let slot = LOGS.get(index).ok_or(AmdViError::NotPresent)?;
    let mut phys = slot.load(Ordering::Acquire);
    if phys == 0 {
        phys = allocate_table().map_err(|_| AmdViError::NoFrames)?;
        slot.store(phys, Ordering::Release);
    }
    // SAFETY: eKisNonos <ekisanon@proton.me> - the unit is stopped, so nothing is appended
    // while the base and pointers change; the page lives as long as the kernel.
    unsafe {
        unit.write64(regs::EVENT_LOG_BASE, regs::ring_base(phys));
        unit.write64(regs::EVENT_HEAD, 0);
        unit.write64(regs::EVENT_TAIL, 0);
    }
    Ok(())
}

/// After an overflow a unit logs nothing more until EventLogEn is cycled
/// off, the overflow cleared, the log emptied, on again.
pub(super) fn restart_log(index: usize, unit: &Unit) {
    let (Some(control), Some(slot)) = (unit.read64(CONTROL), LOGS.get(index)) else {
        return;
    };
    if let Ok(words) = Frame::at(slot.load(Ordering::Acquire)) {
        words.zero();
    }
    // SAFETY: eKisNonos <ekisanon@proton.me> - logging is off while the pointers move, and
    // the page stays those of the kernel; nothing here maps or translates.
    unsafe {
        unit.write64(CONTROL, control & !EVENT_LOG_EN);
        unit.write64(regs::STATUS, regs::STATUS_EVENT_OVERFLOW);
        unit.write64(regs::EVENT_HEAD, 0);
        unit.write64(regs::EVENT_TAIL, 0);
        unit.write64(CONTROL, control | EVENT_LOG_EN);
    }
}
