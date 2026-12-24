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

//! The verdict on the boot aggregate, pure. The aggregate is one format 7
//! STARK over the table of every capsule manifest the kernel holds, each
//! entry the Poseidon measurement of a manifest's bytes. Before init the
//! kernel measures each manifest it carries and asks the proof for the
//! table: the boot is refused when the proof does not hold, when the table
//! counts other manifests, or when any entry is not the manifest the kernel
//! measured. A kernel built to check an aggregate and carrying none is
//! refused too; only a kernel built without the check is unproven, and that
//! is never passed. What the proof binds and what it does not is in
//! docs/security/boot-aggregate.md.

use super::signed::SignedRefusal;

/// Why the aggregate was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The blob is malformed, the root is missing, or the proof does not hold.
    Proof,
    /// The table holds another number of manifests than the kernel carries.
    Count,
    /// Entry `n` is not the measurement of the kernel's manifest `n`.
    Digest(u16),
    /// The kernel was built to check an aggregate and carries none.
    Missing,
    /// A release kernel: the proof holds, but its root is not signed for this
    /// kernel by the trust anchor (signed.rs).
    Release(SignedRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// This kernel was built without the check.
    Unproven,
    /// The proof holds and every entry is the manifest the kernel measured.
    Passed {
        count: u16,
    },
    Refused(Refusal),
}

/// The verdict of a kernel built with the check, for an aggregate that is
/// `present` or not (absent is refused, never unproven), whose proof gave
/// `table` (None when it did not hold), against `measured`, the kernel's
/// measurement of each manifest it carries, in the order the table names them.
pub fn judge(present: bool, table: Option<&[[u8; 32]]>, measured: &[[u8; 32]]) -> Verdict {
    if !present {
        return Verdict::Refused(Refusal::Missing);
    }
    let Some(table) = table else {
        return Verdict::Refused(Refusal::Proof);
    };
    if table.len() != measured.len() || table.len() > usize::from(u16::MAX) {
        return Verdict::Refused(Refusal::Count);
    }
    for (i, (proved, held)) in table.iter().zip(measured).enumerate() {
        if proved != held {
            return Verdict::Refused(Refusal::Digest(i as u16));
        }
    }
    Verdict::Passed { count: table.len() as u16 }
}
