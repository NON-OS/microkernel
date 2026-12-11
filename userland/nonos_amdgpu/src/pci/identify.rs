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

use super::family::Family;
use super::table::{DISCRETE, INTEGRATED, VENDOR_AMD};

/// PCI base class 03h, display controller.
const CLASS_DISPLAY: u8 = 0x03;

/// The configuration-space fields identification reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Function {
    pub vendor: u16,
    pub device: u16,
    pub class: u8,
}

/// Why a function is not that of the driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The function of Another vendor.
    NotAmd { vendor: u16 },
    /// An AMD function that is not a display controller (audio, USB).
    NotDisplay { class: u8 },
    /// A known RDNA2 APU: it shares system memory and has no VRAM.
    Integrated { device: u16, name: &'static str },
    /// An AMD display id on no list the driver was built from.
    UnknownDevice { device: u16 },
}

/// The family of `f`, or why the driver does not take it.
pub fn identify(f: &Function) -> Result<Family, Refusal> {
    if f.vendor != VENDOR_AMD {
        return Err(Refusal::NotAmd { vendor: f.vendor });
    }
    if f.class != CLASS_DISPLAY {
        return Err(Refusal::NotDisplay { class: f.class });
    }
    if let Some(&(_, family)) = DISCRETE.iter().find(|(id, _)| *id == f.device) {
        return Ok(family);
    }
    match INTEGRATED.iter().find(|(id, _)| *id == f.device) {
        Some(&(device, name)) => Err(Refusal::Integrated { device, name }),
        None => Err(Refusal::UnknownDevice { device: f.device }),
    }
}
