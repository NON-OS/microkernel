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

//! What the kept disk carries against the loader copy of the store, and
//! what follows from it for every read, write and the copy. Pure, so
//! `kernel_proofs` holds it.

use super::head_verdict::Head;
use super::BlockDeviceError as E;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The store the loader read.
    Agrees,
    /// The boot disk, with another store: failed for the boot.
    Failed,
    /// Not the disk the loader read the copy from: the copy is set aside.
    Foreign,
    /// No copy to compare.
    Unchecked,
}

/// The verdict of a disk about to be kept. `own`: the loader read the copy
/// from the disk it named. `present`: a copy is there. `fits`: the span
/// the copy covers lies inside the store of the disk. `head` compares it.
/// An Err keeps nothing: the head could not be read, and is asked again.
pub(super) fn verdict_of(
    own: bool,
    present: bool,
    fits: bool,
    head: impl FnOnce() -> Head<E>,
) -> Result<Verdict, E> {
    match (own, present) {
        (false, true) => return Ok(Verdict::Foreign),
        (false, false) => return Ok(Verdict::Unchecked),
        (true, _) if !fits => return Ok(Verdict::Failed),
        (true, _) => {}
    }
    match head() {
        Head::Agrees => Ok(Verdict::Agrees),
        Head::Differs => Ok(Verdict::Failed),
        Head::ReadFailed(e) => Err(e),
        Head::NoRoom | Head::Unsteady => Err(E::DeviceFailure),
    }
}

/// The kept disk for any read or write of it: DeviceFailure once it is
/// failed for the boot, None while nothing is kept.
pub(super) fn usable_of<B>(kept: Option<(B, Verdict)>) -> Result<Option<B>, E> {
    match kept {
        Some((_, Verdict::Failed)) => Err(E::DeviceFailure),
        k => Ok(k.map(|k| k.0)),
    }
}

/// Whether the copy is set aside. Until a disk is kept it answers, but not
/// when the loader named its disk and read the copy from another: the boot
/// disk may carry another store, and a read the copy answered could not be
/// asked of it again.
pub(super) fn set_aside_of(v: Option<Verdict>, b_named: bool, own: bool) -> bool {
    match v {
        Some(Verdict::Foreign) => true,
        Some(Verdict::Agrees | Verdict::Failed | Verdict::Unchecked) => false,
        None => b_named && !own,
    }
}

/// Whether a store read asks the copy first: a disk failed for the boot is
/// never read, and only a kept disk whose rows say so reads past the copy.
pub(super) fn copy_first(v: Option<Verdict>, kept_copy_answers: Option<bool>) -> bool {
    v == Some(Verdict::Failed) || kept_copy_answers.unwrap_or(true)
}
