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

//! Where the boot identity reaches the framebuffer, the real source.

#[path = "../../src/paging/constants.rs"]
pub mod constants;

#[path = "../../src/paging/fb_window.rs"]
pub mod fb_window;

/// The way out of the loader through the new tables, and the walk it reads.
#[path = "../../src/paging/leaving.rs"]
pub mod leaving;
#[path = "../../src/paging/walk.rs"]
pub mod walk;

/// What the kernel can read of what the loader leaves.
// On aarch64 the loader's bound is u64::MAX, so its comparison with it holds
// for every address by design; the lint of an always-true comparison is that.
#[cfg_attr(target_arch = "aarch64", allow(clippy::absurd_extreme_comparisons))]
#[path = "../../src/paging/readable.rs"]
pub mod readable;

/// Permissions of single pages, over tables in the memory of the test.
#[path = "../../src/paging/narrow.rs"]
pub mod narrow;
#[path = "../../src/paging/table.rs"]
pub mod table;
