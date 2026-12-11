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

//! The outward types of the AIC driver: the register window it is driven
//! through, why an AIC is refused, and what one event read came to.

/// One window of 32-bit registers, by byte offset into it.
pub trait Regs {
    fn read(&self, offset: u32) -> u32;
    fn write(&self, offset: u32, value: u32);
}

/// Why an AIC was not taken on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Its capability registers report counts no layout is built from.
    Counts,
    /// Its registers run past the core window the device tree gives.
    CoreWindow,
    /// The event register lies outside the window it is read from.
    EventWindow,
}

impl Refused {
    pub fn reason(self) -> &'static str {
        match self {
            Refused::Counts => "the Apple AIC reports interrupt counts this kernel does not accept",
            Refused::CoreWindow => "the Apple AIC's registers run past its core window",
            Refused::EventWindow => "the Apple AIC's event register is outside its event window",
        }
    }
}

/// What one read of the event register came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// Nothing is pending.
    Nothing,
    /// The interrupt behind kernel line `line`, now masked until `finish`.
    Line(u32),
    /// An interrupt with no kernel line. The read masked it, and it stays
    /// masked: nothing can serve it.
    Stranded { die: u32, irq: u32 },
    /// One of the IPIs of AIC1, which the kernel never unmasks. It has been
    /// acknowledged.
    StrayIpi,
    /// An event of a kind this driver does not know.
    Unknown(u32),
}
