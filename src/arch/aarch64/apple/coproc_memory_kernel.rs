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

//! The memory of a coprocessor (coproc_memory.rs) in the kernel: its runs mapped
//! in an IOMMU domain the stream of the coprocessor is attached to, from frames
//! the allocator zeroes, scrubbed again before they go back.

use crate::arch::aarch64::mmu::pointer::ram_span;
use crate::memory::addr::PhysAddr;
use crate::memory::iommu::{IommuDomain, IommuError, IommuProtection};
use crate::memory::phys::{alloc_contiguous, free_contiguous, AllocFlags};

use super::coproc_memory_types::{DmaFrames, DmaSpace, Mapped, RUN};

const FRAME: u64 = 4096;

/// The domain of the coprocessor, owned: dropping it (after `CoprocMemory::stop`
/// unmapped and freed every run) turns its streams off and frees its tables.
pub struct DomainSpace(pub IommuDomain);

impl DmaSpace for DomainSpace {
    fn map(&mut self, iova: u64, pa: u64, len: u64) -> Mapped {
        // SAFETY: `[pa, pa + len)` is a run `RunFrames::take` handed to
        // the memory of the coprocessor, which holds it until `stop` has unmapped
        // it; the coprocessor reads and writes its RTKit buffers.
        let r = unsafe {
            self.0.map(iova, PhysAddr::new(pa), len as usize, IommuProtection::READ_WRITE)
        };
        match r {
            Ok(()) => Mapped::Yes,
            Err(IommuError::Stranded | IommuError::Uncommitted) => Mapped::Stranded,
            Err(_) => Mapped::No,
        }
    }

    /// Done once nothing of the run is mapped: pages a stranded map never
    /// reached answer `NotMapped` after the rest are out.
    fn unmap(&mut self, iova: u64, len: u64) -> bool {
        matches!(self.0.unmap(iova, len as usize), Ok(()) | Err(IommuError::NotMapped))
    }
}

/// Runs of whole 16 KiB pages, 16 KiB aligned.
pub struct RunFrames;

impl DmaFrames for RunFrames {
    /// A run of `len` plus three frames holds an aligned run of `len`; the
    /// frames either side go straight back.
    fn take(&mut self, len: u64) -> Option<u64> {
        let want = usize::try_from(len / FRAME).ok()?;
        let slack = (RUN / FRAME) as usize - 1;
        let base = alloc_contiguous(want.checked_add(slack)?, AllocFlags::ZERO)?;
        let at = base.checked_add(RUN - 1)? & !(RUN - 1);
        let head = ((at - base) / FRAME) as usize;
        if head > 0 {
            let _ = free_contiguous(base, head);
        }
        if slack > head {
            let _ = free_contiguous(at + len, slack - head);
        }
        // Only memory the kernel can scrub on its return is handed out.
        if ram_span(at, len).is_none() {
            let _ = free_contiguous(at, want);
            return None;
        }
        Some(at)
    }

    fn write(&mut self, pa: u64, bytes: &[u8]) {
        if let Some(at) = ram_span(pa, bytes.len() as u64) {
            // SAFETY: `pa` starts a run of at least `bytes.len()` bytes `take`
            // handed out, which no device reaches yet and nothing else holds;
            // the direct map covers it.
            unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
        }
    }

    fn give_back(&mut self, pa: u64, len: u64) {
        if let Some(at) = ram_span(pa, len) {
            // SAFETY: `[pa, pa + len)` is a run `take` handed out, now
            // unmapped from the coprocessor and reached by nothing else; the
            // direct map covers it for the life of the kernel.
            unsafe { core::ptr::write_bytes(at, 0, len as usize) };
        }
        let _ = free_contiguous(pa, (len / FRAME) as usize);
    }
}
