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

mod allocate_block;
mod allocate_image;
pub mod block_layout;
mod copy_payload;
mod entry_in_range;
mod footprint;
mod image_record;
pub mod image_rules;
mod load_exec_kernel;
mod load_segments;
mod placement;
mod segment_fit;
mod zero_tail;

pub use load_exec_kernel::load_exec_kernel;
