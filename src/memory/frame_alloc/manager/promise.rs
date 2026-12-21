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
//! `FramePromise`: the frames one load takes, promised before it takes the
//! first (phys/allocator/promised.rs). The loader takes every page frame of
//! an image under it, and the frames it leaves are given back when it is
//! dropped. A load does not yield, so no kill parks it with the promise
//! held.

use super::global::get_allocator;
use crate::memory::addr::PhysAddr;
use crate::memory::phys::PhysPromise;

/// Frames promised to one load and not yet taken.
#[must_use = "the promise is given back as soon as it is dropped"]
pub struct FramePromise {
    phys: PhysPromise,
}

impl FramePromise {
    /// Promise `pages` frames, only when `keep` frames stay free beyond every
    /// promise outstanding; None refuses.
    #[must_use]
    pub fn new(pages: usize, keep: usize) -> Option<Self> {
        PhysPromise::new(pages, keep).map(|phys| Self { phys })
    }

    /// One frame of the promise; None once all are taken or none is free.
    pub fn frame(&mut self) -> Option<PhysAddr> {
        let frame = self.phys.frame()?;
        get_allocator().lock().count_promised();
        Some(PhysAddr::new(frame.0))
    }
}
