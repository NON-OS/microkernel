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

//! The out-of-map DMA probe, built only with `dma-escape-probe`: descriptor
//! 0 is pointed at a device address no grant of this capsule covers, so the
//! write the device makes for it lands outside its IOMMU map. The broker
//! never places a grant below IOVA_BASE (kernel confine/iova_space.rs), so
//! ESCAPE_IOVA is unmapped in every capsule domain.
#![cfg(feature = "dma-escape-probe")]

use super::fault::Fault;
use super::layout::Queue;

/// One page above zero and below the first IOVA the broker hands out.
pub const ESCAPE_IOVA: u64 = 0x1000;

impl Queue {
    /// Post one device-writable request at `iova` in place of the buffer,
    /// then put the buffer address back. The request stays with the device:
    /// the queue is stalled, so only a reset makes it usable again.
    pub fn post_outside(&mut self, iova: u64) -> Result<(), Fault> {
        let kept = self.buf_phys;
        self.buf_phys = iova;
        let posted = self.post();
        self.buf_phys = kept;
        self.stalled = true;
        posted
    }
}
