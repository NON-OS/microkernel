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
//! What a block lend is refused for, in the order it is asked
//! (docs/kernel/tide-direct-read.md, B2), pure: kernel_proofs::block_lend.
//!
//! A lend is the other half of a scanout import. The kernel puts a surface
//! the reader holds attached into the domain of the driver of the drive for one
//! read; the device writes the frames and never reads them, so a read can
//! leave nothing of the reader in the device. It is never made for a
//! drive nothing confines, never of a surface the reader does not hold,
//! never of one it may not write, and never past the ceiling of the block class.
//! It carries the pages the planned read writes and no others.
//! The drive writes what is lent: a reader holding only a read-only share
//! would have the drive write the frames of another capsule for it.

/// The device writes a lent frame and never reads it.
pub(crate) const DEVICE_READS: bool = false;
pub(crate) const DEVICE_WRITES: bool = true;

/// The most pages one lend holds: the block class ceiling a call.
pub(crate) const LEND_PAGES_MAX: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LendRefusal {
    /// The driver holds no one drive ready to be lent to.
    NoDevice,
    /// No IOMMU in service confines the drive: nothing is lent.
    Unconfined,
    /// The reader does not hold the surface attached.
    NotAttached,
    /// The reader holds the surface attached but may not write it: neither
    /// its owner nor a receiver of a writable share.
    NotWritable,
    /// The read wants no pages, or more than LEND_PAGES_MAX.
    Size,
    /// The surface has fewer pages than the read wants.
    Short,
    /// The domain had no room or would not map the run.
    Failed,
    /// The domain of the driver holds HELD_PAGES_MAX pages of runs from reads it
    /// did not answer: nothing more is lent to it until it restarts.
    Held,
}

/// The most pages of IOVA runs the domain of a driver holds from lends whose
/// reads it did not answer, which come back only when it restarts: four
/// whole lends.
pub(crate) const HELD_PAGES_MAX: usize = 4096;

/// Whether a lend of `wanted` pages may be made to a domain that holds
/// `held` pages already: never past HELD_PAGES_MAX, so a driver that keeps
/// failing reads runs out of nothing but the direct path.
pub(crate) fn admit_held(held: usize, wanted: usize) -> Result<(), LendRefusal> {
    match held.checked_add(wanted) {
        Some(total) if total <= HELD_PAGES_MAX => Ok(()),
        _ => Err(LendRefusal::Held),
    }
}

/// The device side, asked first: whether the driver holds one drive ready,
/// and whether a remapping unit confines it.
pub(crate) fn admit(held: bool, iommu: bool) -> Result<(), LendRefusal> {
    match (held, iommu) {
        (false, _) => Err(LendRefusal::NoDevice),
        (true, false) => Err(LendRefusal::Unconfined),
        (true, true) => Ok(()),
    }
}

/// The surface side, under the gate of the registry: `writable` when the reader
/// owns the surface or a share named it a writable receiver, `held` the
/// surface pages and `wanted` the pages the planned read writes.
pub(crate) fn admit_surface(
    attached: bool,
    writable: bool,
    held: usize,
    wanted: usize,
) -> Result<(), LendRefusal> {
    if !attached {
        return Err(LendRefusal::NotAttached);
    }
    if !writable {
        return Err(LendRefusal::NotWritable);
    }
    if wanted == 0 || wanted > LEND_PAGES_MAX {
        return Err(LendRefusal::Size);
    }
    if wanted > held {
        return Err(LendRefusal::Short);
    }
    Ok(())
}

/// How many of a surface `held` pages a lend of `wanted` carries: the
//those of / planned read, from the first page of the surface, and never the rest.
pub(crate) fn lent_pages(held: usize, wanted: usize) -> usize {
    wanted.min(held)
}

/// What becomes of the IOVA of a lend run once its read returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AfterRead {
    /// The driver answered the read: it is finished, the run goes back.
    GiveBack,
    /// The read failed, timed out or came back garbled, and may still be
    /// in the queue of the drive: the frames leave the domain, but the run is
    /// held from every later lend until the domain of the driver goes with it.
    Hold,
}

/// A run goes back only after a read the driver answered.
pub(crate) fn after_read<E>(done: &Result<(), E>) -> AfterRead {
    match done {
        Ok(()) => AfterRead::GiveBack,
        Err(_) => AfterRead::Hold,
    }
}

/// What the remapping unit left of a lend map it did not make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unmade {
    /// No unit confines the drive: nothing was mapped.
    Unconfined,
    /// The unit refused the run and took back what it had mapped.
    Failed,
    /// The unit mapped part of the run and would not take it back.
    Stranded,
}

/// The refusal a map the unit did not make answers, and whether the
/// the frames of the surface are quarantined: a stranded run leaves them reachable.
pub(crate) fn unmade(u: Unmade) -> (LendRefusal, bool) {
    match u {
        Unmade::Unconfined => (LendRefusal::Unconfined, false),
        Unmade::Failed => (LendRefusal::Failed, false),
        Unmade::Stranded => (LendRefusal::Failed, true),
    }
}
