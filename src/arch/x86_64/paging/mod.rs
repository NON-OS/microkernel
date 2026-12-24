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

//! x86_64 paging helpers: CR3 read and write, removal of the boot identity
//! map and its liveness flag, and the PCID/INVPCID support check.

mod adopt_root;
mod boot_identity;
mod clear_low_half;
mod direct_map_span;
mod read_cr3;
mod tagged_tlb;
mod write_cr3;

pub use adopt_root::adopt_root;
pub use boot_identity::boot_identity_live;
pub use clear_low_half::clear_low_half;
pub use read_cr3::read_cr3;
pub use tagged_tlb::supports_tagged_invalidation;
