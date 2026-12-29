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

use super::super::refused::Refused;
use super::super::regs::{PARAMS3, PARAMS4, PROTECT, WINDOW_LEN};
use super::super::set::{DartSet, Unit};
use super::super::unit::{DartError, DartRegs};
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
    let (mut units, mut tally) = (Vec::new(), Tally::default());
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
            Err(e) => tally.refused(d.base, words, matches!(e, DartError::Locked)),
        }
    }
    tally.say(darts.count, units.len());
    if units.is_empty() {
        return Err("no described DART the driver can use");
    }
    let count = units.len();
    *SET.lock() = Some(DartSet::new(units));
    Ok(count)
}

/// Why described DARTs were left out: how many for each reason, then the raw
/// PARAMS3, PARAMS4 and PROTECT words with every DART that read them. All zero
/// is a DART not powered, a nonzero width one the driver refuses.
#[derive(Default)]
struct Tally {
    unmapped: u64,
    locked: u64,
    geometry: u64,
    refused: Refused,
}

/// Windows named on one line, so that it fits the width of a panel.
const BASES_PER_LINE: usize = 7;

impl Tally {
    fn refused(&mut self, base: u64, words: [u32; 3], locked: bool) {
        *(if locked { &mut self.locked } else { &mut self.geometry }) += 1;
        self.refused.add(base, words);
    }

    fn say(&self, described: usize, kept: usize) {
        let counts = [described as u64, kept as u64, self.locked, self.geometry, self.unmapped];
        super::summary::keep(counts, self.refused.first());
        let mut l = Line::new();
        l.str(b"[DART] ").dec(described as u64).str(b" described, ").dec(kept as u64);
        l.str(b" usable; locked ").dec(self.locked).str(b", geometry refused ");
        l.dec(self.geometry).str(b", window not mapped ").dec(self.unmapped);
        l.end();
        for group in &self.refused.0 {
            let [p3, p4, protect] = group.words;
            let mut l = Line::new();
            l.str(b"[DART] refused ").dec(group.bases.len() as u64);
            l.str(b": PARAMS3 ").hex(u64::from(p3));
            l.str(b" (oas ").dec(u64::from(p3 >> 24 & 0x3f)).str(b" ias ");
            l.dec(u64::from(p3 >> 16 & 0x3f)).str(b") PARAMS4 ").hex(u64::from(p4));
            l.str(b" PROTECT ").hex(u64::from(protect)).end();
            for bases in group.bases.chunks(BASES_PER_LINE) {
                let mut l = Line::new();
                l.str(b"[DART]  at");
                bases.iter().for_each(|base| {
                    l.str(b" ").hex(*base);
                });
                l.end();
            }
        }
    }
}
