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

//! The developer workbench: a confined tier where code built on this machine
//! runs, apart from everything production trusts: its rules, its registry,
//! the gate its members' messages pass, and the person's consent to widen
//! one.

pub mod ask;
pub mod consent;
pub mod gate;
pub mod registry;
pub mod rule;
mod strip;

pub(crate) use strip::band_of;

use crate::capabilities::Capability;

// The rule files spell the bits out so they stand alone; the kernel's table is
// the authority, and these fail the build the moment the two disagree.
const _: () = assert!(rule::caps::CORE_EXEC == Capability::CoreExec.bit());
const _: () = assert!(rule::caps::IPC == Capability::IPC.bit());
const _: () = assert!(rule::caps::MEMORY == Capability::Memory.bit());
const _: () = assert!(rule::caps::FOREIGN_EXEC == Capability::ForeignExec.bit());
const _: () = assert!(rule::caps::WORKBENCH == Capability::Workbench.bit());
const _: () = assert!(
    rule::caps::WB_ROLE_CAPS & crate::process::core::AMBIENT_CAPS
        == crate::process::core::AMBIENT_CAPS,
    "the workbench role must hold the ambient set"
);
/// Whether `word` holds every bit of `bits`.
const fn holds(word: u64, bits: u64) -> bool {
    word & bits == bits
}

// A grant can never hand out the workbench bit. Written through `holds` so
// the check reads the same while `GRANTABLE` is still the empty word.
const _: () = assert!(!holds(rule::caps::GRANTABLE, Capability::Workbench.bit()));
/// Whether two eight-byte magics differ anywhere.
const fn differ(a: &[u8; 8], b: &[u8; 8]) -> bool {
    let mut i = 0;
    while i < 8 {
        if a[i] != b[i] {
            return true;
        }
        i += 1;
    }
    false
}

// A workbench tag must never read as a local-build trailer.
const _: () = assert!(differ(&rule::trailer::MAGIC, crate::security::local_build::MAGIC));
