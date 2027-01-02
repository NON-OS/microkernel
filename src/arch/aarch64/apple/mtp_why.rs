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

//! Closer to why MTP stands still than its step alone: what its CPU and the
//! power states said when a start ran out of time, and what the HID transport
//! has sent, taken and answered since, and what its DART stopped. Pure.

use super::asc_cpu::{Words, CPU_RUN};
use super::dchid_pump::Pump;
use super::dchid_start::Start;
use super::mtp_range::FIRMWARE;
use super::mtp_state::{Off, Reached};
use super::rtkit_boot::Phase;
use crate::arch::aarch64::iommu::dart::unit_types::Fault;
use crate::arch::aarch64::iommu::dart::was::Was;
use crate::memory::iommu::IommuError;

/// Either bit of the status word set reads as an idle CPU (macOS 26.7.3,
/// 25G342).
const CPU_IDLE: u32 = 0b11;

/// The codes of a fault at an address without an entry, each of one level of
/// the walk: no TTBR, PGD, PMD or PTE. A refused write is 0x10 and a refused
/// read 0x20 (DART_T8110_ERROR_*, drivers/iommu/apple-dart.c:123-128,
/// AsahiLinux/linux at 7ca6b7fb9274); only on the older t8020 is 8 a write.
const NO_ENTRY: [u16; 4] = [1, 2, 4, 8];

/// Why there is no domain for MTP: where no DART at all is in service that is
/// why, and not the domain.
pub fn domain(e: IommuError, was: Option<Was>) -> Off {
    match attach(e, was) {
        off @ (Off::Locked | Off::NoUnit) => off,
        _ => Off::NoDomain,
    }
}

/// Why the stream of MTP would not attach, to a DART that left that stream as
/// `was`. One that is locked is not in service either, or is refused later.
pub fn attach(e: IommuError, was: Option<Was>) -> Off {
    match e {
        _ if was == Some(Was::Locked) => Off::Locked,
        IommuError::NoIommu | IommuError::NotInitialized => Off::NoUnit,
        IommuError::InvalidDevice => Off::NoStream,
        IommuError::BackendFault => Off::Unit,
        _ => Off::Attach,
    }
}

/// What a fault of the DART of MTP says, its stream attached being `ours`.
/// A stream of another number reaches nothing, whatever it asks for.
pub fn fault(f: Fault, ours: u8) -> Off {
    match f {
        _ if f.stream != ours => Off::OtherStream,
        _ if !NO_ENTRY.contains(&f.code) => Off::NotLet,
        _ if FIRMWARE.contains(&f.iova) => Off::OwnFirmware,
        _ => Off::NotGiven,
    }
}

/// How a start stood when it was given up.
#[derive(Clone, Copy, Debug)]
pub struct Stood {
    pub phase: Phase,
    /// The power states reported last, 0 where none was.
    pub iop: u16,
    pub ap: u16,
    pub found: Words,
    /// Read before the CPU was halted.
    pub left: Words,
}

impl Stood {
    /// `off`, or what it waited for where that is only that time ran out.
    pub fn why(&self, off: Off) -> Off {
        if off != Off::Timeout {
            return off;
        }
        match self.phase {
            _ if self.left.control == u32::MAX => Off::NothingThere,
            Phase::Hello if self.found.control & CPU_RUN != 0 => Off::Asleep,
            Phase::Hello if self.left.control & CPU_RUN == 0 => Off::NotRun,
            Phase::Hello if self.left.status & CPU_IDLE != 0 => Off::Idle,
            Phase::Power if self.iop != 0 => Off::IopPower,
            Phase::ApPower if self.ap == 0 => Off::ApSilent,
            Phase::ApPower => Off::ApPower,
            // Both were on once, and the coprocessor left that state.
            Phase::Running => Off::IopPower,
            _ => off,
        }
    }
}

/// How far the keyboard is with RTKit running.
pub fn transport(hid: &Start, pump: &Pump) -> Reached {
    let named = |name: &[u8]| hid.ifaces.iter().position(|i| i.is_some_and(|i| i.name() == name));
    let of_keyboard = |bits: u16| named(b"keyboard").is_some_and(|i| bits & 1 << i != 0);
    match Reached::of(&hid.ifaces) {
        Reached::Running if hid.ifaces.iter().any(Option::is_some) => Reached::Others,
        Reached::Running if pump.taken > 0 => Reached::Nameless,
        Reached::Running if pump.refused > 0 => Reached::Garbled,
        Reached::Enabling | Reached::NotEnabled if pump.stuck => Reached::Untaken,
        Reached::NotEnabled if of_keyboard(hid.unanswered) => Reached::Unanswered,
        Reached::Enabled if of_keyboard(hid.unready) => Reached::Unready,
        reached => reached,
    }
}
