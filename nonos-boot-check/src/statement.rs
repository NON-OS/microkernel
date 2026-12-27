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

//! The statement a boot slot proves, and its check by the gate.

use nonos_attest_path::{boot_context, parse_v4, root_words, Kind};
use nonos_boot_measure::gate::{kernel_membership, membership, BootError, BOOT_EPOCH};
use nox_verify::attest::words;
use nox_verify::statements::ATTEST;

/// The two slots a boot proves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Kernel,
    Loader,
}

impl Slot {
    pub const fn kind(self) -> Kind {
        match self {
            Slot::Kernel => Kind::Kernel,
            Slot::Loader => Kind::Bootloader,
        }
    }

    /// The kind word of the statement: 0 a kernel, 3 a loader.
    pub const fn code(self) -> u8 {
        self.kind() as u8
    }

    pub const fn from_code(c: u8) -> Option<Slot> {
        match c {
            0 => Some(Slot::Kernel),
            3 => Some(Slot::Loader),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Slot::Kernel => "kernel",
            Slot::Loader => "loader",
        }
    }
}

/// What is proven: `measurement` is enrolled for `slot` under `root` at the
/// boot epoch. `words` are the public inputs of the STARK, derived from the
/// three, never taken on their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Statement {
    pub slot: Slot,
    pub root: [u8; 32],
    pub measurement: [u8; 32],
    pub epoch: u64,
    pub words: [u64; 9],
}

impl Statement {
    /// `None` for a root that is not four field words.
    pub fn new(slot: Slot, root: [u8; 32], measurement: [u8; 32]) -> Option<Statement> {
        let ctx = boot_context(&measurement, BOOT_EPOCH);
        let words = words(root_words(&root)?, &ctx, slot.code() as u64)?;
        Some(Statement { slot, root, measurement, epoch: BOOT_EPOCH, words })
    }
}

/// The trailer checked for the statement exactly as the gate of its slot
/// checks it at boot: path to the root, then the STARK over the words.
pub fn check(s: &Statement, trailer: &[u8]) -> Result<(), BootError> {
    match s.slot {
        Slot::Kernel => kernel_membership(&s.root, &s.measurement, trailer),
        Slot::Loader => membership(&s.root, &s.measurement, trailer),
    }
}

/// The STARK proof inside a v4 trailer of `slot`, when it parses.
pub fn proof_of(slot: Slot, trailer: &[u8]) -> Option<&[u8]> {
    parse_v4(trailer, slot.kind(), ATTEST.max_proof_bytes).map(|v| v.proof)
}

/// The format a proof names in its header: 8 or 7, or `None`.
pub fn format_of(proof: &[u8]) -> Option<u8> {
    match nox_verify::gate::format_of(proof)? {
        nox_verify::gate::Format::Eight => Some(8),
        nox_verify::gate::Format::Seven => Some(7),
    }
}
