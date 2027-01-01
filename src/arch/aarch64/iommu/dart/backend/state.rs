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

//! The DARTs the device tree of the boot describes, brought into service: each
//! window mapped for the kernel alone and probed without a write. A DART
//! firmware locked, or of a geometry the tables cannot serve, is left out
//! and said; the others are reset only when their first device attaches.

extern crate alloc;

use alloc::vec::Vec;
use spin::Mutex;

use crate::memory::addr::PhysAddr;
use crate::memory::iommu::IommuError;
use crate::sys::serial::Line;

use super::super::regs::{PARAMS3, PARAMS4, PROTECT, WINDOW_LEN};
use super::super::set::{DartSet, Unit};
use super::super::unit::{DartError, DartRegs};
use super::super::was::Was;
use super::super::window::DartWindow;
use super::tally::Tally;

pub(super) static SET: Mutex<Option<DartSet<DartWindow>>> = Mutex::new(None);

/// The described DARTs the driver never takes, by phandle, and why.
pub(super) static UNTAKEN: Mutex<Vec<(u32, Was)>> = Mutex::new(Vec::new());

pub(super) fn with<T>(
    f: impl FnOnce(&mut DartSet<DartWindow>) -> Result<T, IommuError>,
) -> Result<T, IommuError> {
    f(SET.lock().as_mut().ok_or(IommuError::NotInitialized)?)
}

/// Bring every described DART the driver can use into service; how many.
pub fn bring_up() -> Result<usize, &'static str> {
    let described = super::super::described().ok_or("the device tree names no DART")?;
    let darts = described.as_ref().map_err(|_| "the device tree's DARTs were read wrongly")?;
    let (mut units, mut untaken, mut tally) = (Vec::new(), Vec::new(), Tally::default());
    for d in darts.iter() {
        let Ok(va) =
            crate::memory::mmio::map_device_memory(PhysAddr::new(d.base), WINDOW_LEN as usize)
        else {
            tally.unmapped += 1;
            continue;
        };
        // SAFETY: `map_device_memory` returned a live device mapping of
        // WINDOW_LEN bytes of the registers of the DART, never unmapped.
        let Some(window) = (unsafe { DartWindow::new(va.as_u64(), WINDOW_LEN) }) else {
            tally.unmapped += 1;
            continue;
        };
        // Said first: a DART that is off can take the machine down when read.
        Line::new().str(b"[DART] reading ").hex(d.base).end();
        let words = [PARAMS3, PARAMS4, PROTECT].map(|r| window.read32(r));
        match Unit::probe(d.phandle, window) {
            Ok(unit) => units.push(unit),
            Err(e) => {
                let by_firmware = e == DartError::Locked;
                untaken.extend(by_firmware.then_some((d.phandle, Was::Locked)));
                tally.refused(d.base, words, by_firmware);
            }
        }
    }
    tally.say(darts.count, units.len());
    *UNTAKEN.lock() = untaken;
    if units.is_empty() {
        return Err("no described DART the driver can use");
    }
    let count = units.len();
    *SET.lock() = Some(DartSet::new(units));
    Ok(count)
}
