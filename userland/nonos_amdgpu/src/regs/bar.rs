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

//! The three memory BARs of an RDNA2 or RDNA3 function, at the indices
//! Linux amdgpu maps them from for every ASIC since Bonaire:
//! amdgpu_device_init (registers, BAR 5), amdgpu_doorbell_init (doorbells,
//! BAR 2) and the aper_base of the GMC code (the VRAM aperture, BAR 0).

use super::offsets::MP0_SMN_C2PMSG_33;

pub const VRAM_BAR: usize = 0;
pub const DOORBELL_BAR: usize = 2;
pub const MMIO_BAR: usize = 5;

/// One decoded BAR. The upper half of a 64-bit BAR is `None` in the array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    pub base: u64,
    pub size: u64,
    pub memory: bool,
    pub is_64: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub vram: Bar,
    pub doorbell: Bar,
    pub mmio: Bar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarRefusal {
    Missing { index: usize },
    NotMemory { index: usize },
    Not64Bit { index: usize },
    /// Size zero or not a power of two, or a base not aligned to it.
    Malformed { index: usize },
    /// The register BAR ends before the last register init reads.
    MmioTooSmall { need: u64, have: u64 },
}

/// The bytes of register space the init path reads, up to the last byte of
/// its highest register.
pub const MMIO_NEED: u64 = MP0_SMN_C2PMSG_33.byte() + 4;

fn take(bars: &[Option<Bar>; 6], index: usize, wide: bool) -> Result<Bar, BarRefusal> {
    let bar = bars[index].ok_or(BarRefusal::Missing { index })?;
    if !bar.memory {
        return Err(BarRefusal::NotMemory { index });
    }
    if wide && !bar.is_64 {
        return Err(BarRefusal::Not64Bit { index });
    }
    if !bar.size.is_power_of_two() || bar.base & (bar.size - 1) != 0 {
        return Err(BarRefusal::Malformed { index });
    }
    Ok(bar)
}

/// The BARs of the function, checked against what the driver maps.
pub fn layout(bars: &[Option<Bar>; 6]) -> Result<Layout, BarRefusal> {
    let vram = take(bars, VRAM_BAR, true)?;
    let doorbell = take(bars, DOORBELL_BAR, true)?;
    let mmio = take(bars, MMIO_BAR, false)?;
    if mmio.size < MMIO_NEED {
        return Err(BarRefusal::MmioTooSmall { need: MMIO_NEED, have: mmio.size });
    }
    Ok(Layout { vram, doorbell, mmio })
}
