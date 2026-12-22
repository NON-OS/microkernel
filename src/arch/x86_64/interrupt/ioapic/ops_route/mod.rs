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

//! I/O APIC routes: vector allocation, programming (direct or remapped),
//! masking, retargeting and freeing.

mod alloc_route;
mod compat;
mod free_vector;
mod line_mode;
mod mask;
#[cfg(feature = "nonos-iommu-amdvi")]
mod program_amd;
#[cfg(feature = "nonos-iommu-intremap")]
mod program_remapped;
mod program_route;
mod program_route_external;
mod retarget;

pub use alloc_route::alloc_route;
pub use compat::compat_allowed;
pub use free_vector::free_vector;
pub use mask::mask;
pub use program_route::program_route;
pub use program_route_external::program_route_external;
pub use retarget::retarget;
