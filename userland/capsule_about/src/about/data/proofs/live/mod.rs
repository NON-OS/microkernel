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

//! Check it yourself: the STARK proofs of this boot, verified in this
//! window by the very check the loader and the kernel gate ran
//! (`nonos_boot_check`), with the time it took on this machine, the
//! statement proven and the size of the proof; and the same on a copy with
//! one byte of the proof changed, which must be refused. What the window
//! cannot read is said, never guessed at.

use alloc::vec::Vec;

use nonos_boot_check::changed::one_byte;
use nonos_boot_check::statement::{format_of, proof_of};
use nonos_boot_check::{check, BootError, Slot, Statement};

/// One slot as read from the kernel: its root, the measurement taken here
/// of the image the kernel serves, and its trailer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inputs {
    pub slot: Slot,
    pub root: [u8; 32],
    pub measurement: [u8; 32],
    pub trailer: Vec<u8>,
}

/// Why the proof bytes of this boot are not here to check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The kernel serves its images only to a holder of DeviceEnum, and this
    /// window does not hold it.
    Authority,
    /// The kernel refused to serve `slot`'s image, with this code.
    Served(Slot, i64),
    /// The kernel served the image, and no trailer could be cut from it.
    NoTrailer(Slot),
    /// No root of `slot` is known to check against.
    NoRoot(Slot),
}

/// One check, as it went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub statement: Statement,
    pub held: Result<(), BootError>,
    /// Milliseconds on this machine's uptime clock, when it could be read.
    pub ms: Option<u64>,
    pub proof_bytes: usize,
    pub format: Option<u8>,
    /// The offset of the byte changed, on a changed copy.
    pub changed_at: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Live {
    #[default]
    Idle,
    Missing(Missing),
    /// The checks, and whether they ran on changed copies.
    Ran(Vec<Ran>, bool),
}

/// The check of one slot, on its trailer or on a copy with one byte of the
/// proof changed. `None` when the root is not a root or there is no proof
/// to change.
pub fn run(i: &Inputs, changed: bool, clock: &dyn Fn() -> Option<u64>) -> Option<Ran> {
    let statement = Statement::new(i.slot, i.root, i.measurement)?;
    let (trailer, changed_at) = match changed {
        true => one_byte(i.slot, &i.trailer).map(|(t, at)| (t, Some(at)))?,
        false => (i.trailer.clone(), None),
    };
    let start = clock();
    let held = check(&statement, &trailer);
    let ms = start.zip(clock()).map(|(a, b)| b.saturating_sub(a));
    let proof = proof_of(i.slot, &trailer);
    let (proof_bytes, format) = (proof.map_or(0, <[u8]>::len), proof.and_then(format_of));
    Some(Ran { statement, held, ms, proof_bytes, format, changed_at })
}

/// The checks of every slot read, or why none could run.
pub fn live(
    read: Result<Vec<Inputs>, Missing>,
    changed: bool,
    clock: &dyn Fn() -> Option<u64>,
) -> Live {
    match read {
        Err(m) => Live::Missing(m),
        Ok(all) => Live::Ran(all.iter().filter_map(|i| run(i, changed, clock)).collect(), changed),
    }
}

/// Whether the checks came out as they must: every true proof verified,
/// every changed one refused by the STARK itself. Nothing run is not a pass.
pub fn as_it_must(runs: &[Ran], changed: bool) -> bool {
    !runs.is_empty()
        && runs.iter().all(|r| match changed {
            false => r.held.is_ok(),
            true => matches!(r.held, Err(BootError::Proof(_))),
        })
}
