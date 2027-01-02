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

//! The paging hardware boundary. Everything the shared paging manager needs
//! from the CPU lives here as a small, arch-neutral surface: the page-table
//! root register, TLB invalidation, and the write-protect override. Each call
//! dispatches to the architecture that owns the instruction sequence, so the
//! manager above stays free of `asm!` and of the register names of any one CPU.

mod boot_identity;
pub mod descriptor;
mod enable_tagged;
mod kernel_address;
mod root;
mod tagged_invalidate;
mod tagged_tlb;
mod tlb;
mod tlb_reach;
mod user_root;
mod walk_root;
mod write_protect;

pub use boot_identity::boot_identity_live;
pub use enable_tagged::enable_tagged_invalidation;
pub use kernel_address::kernel_io;
pub use root::{read_root, write_root};
pub use tagged_invalidate::invalidate_tagged;
pub use tagged_tlb::supports_tagged_invalidation;
pub use tlb::{invalidate_all, invalidate_page};
pub use tlb_reach::{invalidate_page_here, invalidation_reaches_every_cpu, synchronize_fetches};
pub use user_root::{retire_root, seed_user_root, USER_ROOT_HOLDS_KERNEL};
pub use walk_root::{root_for, root_in};
pub use write_protect::{disable_write_protection, enable_write_protection};
