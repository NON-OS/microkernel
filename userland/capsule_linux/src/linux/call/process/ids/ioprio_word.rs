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
//! The I/O priority word of ioprio_get and ioprio_set: a class in bits 13
//! to 15 and a level below it. Pure, so the host proofs hold it.

pub const CLASS_NONE: u32 = 0;
pub const CLASS_RT: u32 = 1;
pub const CLASS_BE: u32 = 2;
pub const CLASS_IDLE: u32 = 3;

const SHIFT: u32 = 13;
const LEVELS: u32 = 8;

/// Why ioprio_set refuses a word.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The real-time class, which needs CAP_SYS_NICE: EPERM.
    Privilege,
    /// No such class, or a level the class does not have: EINVAL.
    Invalid,
}

pub fn class(word: u32) -> u32 {
    (word >> SHIFT) & 7
}

pub fn level(word: u32) -> u32 {
    word & ((1 << SHIFT) - 1)
}

pub fn word(class: u32, level: u32) -> u32 {
    (class << SHIFT) | level
}

/// The check Linux makes before it looks for the process named, for a
/// process without CAP_SYS_NICE.
pub fn check(w: u32) -> Result<(), Refusal> {
    match class(w) {
        CLASS_RT => Err(Refusal::Privilege),
        CLASS_BE if level(w) >= LEVELS => Err(Refusal::Invalid),
        CLASS_BE | CLASS_IDLE => Ok(()),
        CLASS_NONE if level(w) == 0 => Ok(()),
        _ => Err(Refusal::Invalid),
    }
}

/// What ioprio_get reports for a kept word: the class NONE follows the
/// nice value, best effort at level (nice + 20) / 5.
pub fn effective(kept: u32, nice: i64) -> u32 {
    match class(kept) {
        CLASS_NONE => word(CLASS_BE, ((nice.clamp(-20, 19) + 20) / 5) as u32),
        _ => kept,
    }
}
