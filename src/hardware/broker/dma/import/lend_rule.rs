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
//! Which of a caller pages the kernel may lend a block device for one
//! read (docs/kernel/tide-direct-read.md, B2), pure: kernel_proofs::block_lend.
//!
//! A lend is the other half of a scanout import. The device writes the
//! frames and never reads them, so a read can leave nothing of the caller
//! in the device; it lasts one call, taken out before the call returns.
//! Only pages the caller has mapped for itself now may be lent, writable and
//! none executable, each frame once: a frame the caller cannot write is not
//! its buffer, and an executable one is code the drive could rewrite. A lend
//! is never made for a device nothing confines, and never past the block
//! the ceiling of the class.

extern crate alloc;

use alloc::vec::Vec;

/// The device writes a lent frame and never reads it.
pub const DEVICE_READS: bool = false;
pub const DEVICE_WRITES: bool = true;

/// The most pages one lend holds: the block class ceiling a call.
pub const LEND_PAGES_MAX: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LendRefusal {
    /// The driver of No block device holds the claim of the drive.
    NoDevice,
    /// No IOMMU in service confines the drive: nothing is lent.
    Unconfined,
    /// No pages, or more than LEND_PAGES_MAX.
    Size,
    /// A page the caller has no mapping of, or none it may touch.
    Unmapped,
    /// A page the caller may not write.
    ReadOnly,
    /// A page the caller may run as code.
    Executable,
    /// A frame a device already reaches: a broker window or a DMA grant.
    DeviceWindow,
    /// The run maps one frame twice.
    Twice,
}

/// One page of the buffer of the caller as its tables map it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufPage {
    pub frame: u64,
    /// The caller may touch it: clear for a page mapped with PROT_NONE.
    pub user: bool,
    pub write: bool,
    pub exec: bool,
}

/// The device side, asked first: whether a driver holds the drive, and
/// whether a remapping unit confines it.
pub fn admit(held: bool, iommu: bool) -> Result<(), LendRefusal> {
    match (held, iommu) {
        (false, _) => Err(LendRefusal::NoDevice),
        (true, false) => Err(LendRefusal::Unconfined),
        (true, true) => Ok(()),
    }
}

/// The frames of `pages`, in page order, when every page may be lent and
/// none is in `reached`, each a run a device reaches as (physical start,
/// length).
pub fn lend_frames(
    pages: &[Option<BufPage>],
    reached: &[(u64, u64)],
) -> Result<Vec<u64>, LendRefusal> {
    if pages.is_empty() || pages.len() > LEND_PAGES_MAX {
        return Err(LendRefusal::Size);
    }
    let mut frames: Vec<u64> = Vec::with_capacity(pages.len());
    for page in pages {
        let page = page.ok_or(LendRefusal::Unmapped)?;
        if !page.user {
            return Err(LendRefusal::Unmapped);
        }
        if !page.write {
            return Err(LendRefusal::ReadOnly);
        }
        if page.exec {
            return Err(LendRefusal::Executable);
        }
        if reached.iter().any(|&(s, l)| page.frame >= s && page.frame < s.saturating_add(l)) {
            return Err(LendRefusal::DeviceWindow);
        }
        if frames.contains(&page.frame) {
            return Err(LendRefusal::Twice);
        }
        frames.push(page.frame);
    }
    Ok(frames)
}
