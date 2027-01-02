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

//! Which faults the walker is asked about once more, and how often in a row.

use crate::arch::aarch64::mmu::KERNEL_SPACE_START;

const EC_DATA_ABORT_SAME: u64 = 0x25;
/// DFSC without its level: a translation fault (Arm ARM, ESR_EL1, ISS of a
/// data abort).
const TRANSLATION: u64 = 0x04;
const WRITE: u64 = 1 << 6;
/// Cache maintenance says write, and needs the right to read.
const MAINTENANCE: u64 = 1 << 8;
/// FAR_EL1 does not hold the address.
const NO_ADDRESS: u64 = 1 << 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

/// The access to ask about: a load or store of the kernel, to a kernel
/// address, that found no translation. None for every other exception.
pub fn asks(esr: u64, far: u64) -> Option<Access> {
    let data_abort = esr >> 26 & 0x3f == EC_DATA_ABORT_SAME;
    let untranslated = esr & 0x3c == TRANSLATION;
    if !data_abort || !untranslated || esr & NO_ADDRESS != 0 || far < KERNEL_SPACE_START {
        return None;
    }
    let write = esr & WRITE != 0 && esr & MAINTENANCE == 0;
    Some(if write { Access::Write } else { Access::Read })
}

/// The fault this CPU went back from last, when it first did, and how many
/// times since.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Last {
    pub far: u64,
    pub elr: u64,
    pub since_us: u64,
    pub times: u64,
}

/// Times one instruction is sent back for one address. The exception entry
/// synchronizes this CPU, so the first is expected to be enough.
pub const MOST: u64 = 8;
/// This long after the first of them the count starts again. Faults that take
/// longer to come back are not one access that never gets through.
pub const GAP_US: u64 = 10_000;

/// What to keep when the instruction is sent back, None when it was sent back
/// too often and the walker and the access do not agree.
pub fn again(last: Last, far: u64, elr: u64, now_us: u64) -> Option<Last> {
    let same = last.far == far && last.elr == elr && now_us.wrapping_sub(last.since_us) < GAP_US;
    let (since_us, times) = if same { (last.since_us, last.times + 1) } else { (now_us, 1) };
    (times <= MOST).then_some(Last { far, elr, since_us, times })
}
