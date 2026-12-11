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
//! drive nothing confines, never of a surface the reader does not hold, and
//! never past the ceiling of the block class.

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
    /// The surface has no pages, or more than LEND_PAGES_MAX.
    Size,
    /// The domain had no room or would not map the run.
    Failed,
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

/// The surface side, under the gate of the registry.
pub(crate) fn admit_surface(attached: bool, pages: usize) -> Result<(), LendRefusal> {
    if !attached {
        return Err(LendRefusal::NotAttached);
    }
    if pages == 0 || pages > LEND_PAGES_MAX {
        return Err(LendRefusal::Size);
    }
    Ok(())
}
