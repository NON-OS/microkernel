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

//! The DARTs behind the IOMMU contract of the kernel (memory::iommu).

mod calls;
mod frames;
mod left;
mod query;
mod state;
mod summary;
mod tally;

pub use calls::{allocate_domain, attach_device, detach_device, free_domain, map, unmap};
pub use query::{
    address_width, capabilities, fault, identity_devices, in_service, look, select_vendor,
    translates, was_left,
};
pub use state::bring_up;
pub use summary::summary;
