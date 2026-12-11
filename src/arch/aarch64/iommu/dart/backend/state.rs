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

use super::super::regs::WINDOW_LEN;
use super::super::set::{DartSet, Unit};
use super::super::window::DartWindow;

pub(super) static SET: Mutex<Option<DartSet<DartWindow>>> = Mutex::new(None);

pub(super) fn with<T>(
    f: impl FnOnce(&mut DartSet<DartWindow>) -> Result<T, IommuError>,
) -> Result<T, IommuError> {
    f(SET.lock().as_mut().ok_or(IommuError::NotInitialized)?)
}

/// Bring every described DART the driver can use into service; how many.
pub fn bring_up() -> Result<usize, &'static str> {
    let described = super::super::described().ok_or("the device tree names no DART")?;
    let darts = described.as_ref().map_err(|_| "the device tree's DARTs were read wrongly")?;
    let mut units = Vec::new();
    for d in darts.iter() {
        let Ok(va) =
            crate::memory::mmio::map_device_memory(PhysAddr::new(d.base), WINDOW_LEN as usize)
        else {
            Line::new().str(b"[DART] ").hex(d.base).str(b": window not mapped; left out").end();
            continue;
        };
        // SAFETY: `map_device_memory` returned a live device mapping of
        // WINDOW_LEN bytes of the registers of the DART, never unmapped.
        let Some(window) = (unsafe { DartWindow::new(va.as_u64(), WINDOW_LEN) }) else {
            continue;
        };
        match Unit::probe(d.phandle, window) {
            Ok(unit) => units.push(unit),
            Err(_) => {
                let why = b": locked by firmware or of a geometry not served; left out";
                Line::new().str(b"[DART] ").hex(d.base).str(why).end();
            }
        }
    }
    if units.is_empty() {
        return Err("no described DART the driver can use");
    }
    let count = units.len();
    *SET.lock() = Some(DartSet::new(units));
    Ok(count)
}
