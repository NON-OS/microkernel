// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod build;
pub mod constants;
mod fb_window;
mod frame;
mod hold_wx;
mod kernel_pages;
mod leaving;
mod map_directmap;
mod map_framebuffer;
mod map_identity;
mod map_kernel_text;
mod map_own;
mod mapper;
mod narrow;
mod page1g;
mod phys_to_directmap;
mod readable;
mod seg_flags;
#[cfg(target_arch = "x86_64")]
mod switch;
mod table;
mod verify;
mod walk;

pub use build::build_kernel_pml4;
pub use fb_window::{framebuffer_identity_reachable, past_window, IDENTITY_FB_LIMIT};
pub use kernel_pages::{where_kernel_reads, KERNEL_READS};
pub use leaving::{Leaving, Stays};
pub use map_own::Own;
pub use page1g::supports_1gib_pages;
pub use phys_to_directmap::phys_to_directmap_virt;
pub use readable::kernel_reads;
#[cfg(target_arch = "x86_64")]
pub use switch::switch_to_kernel_pml4;
pub use table::PageTable;
