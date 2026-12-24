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

// Mirrors the kernel `crate::memory` parent for the included paging source.
#[cfg(test)]
#[path = "../../../../src/memory/addr"]
pub mod addr {
    mod phys;
    mod virt;

    pub use phys::PhysAddr;
    pub use virt::VirtAddr;
}
pub mod align;
#[cfg(test)]
pub mod frame_alloc;
#[cfg(test)]
pub mod guarded_stack;
pub mod heap;
pub mod iommu;
pub mod layout;
pub mod paging;
pub mod phys;
