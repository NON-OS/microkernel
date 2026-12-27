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

//! What the kernel can read: it reaches what the loader leaves for it through
//! its linear map of physical memory, which ends at DIRECTMAP_SIZE on x86_64.
//! Pure, so the host proofs run this file.

use super::constants::DIRECTMAP_SIZE;

/// The last physical byte the kernel reads. An aarch64 kernel builds a map of
/// its own over the memory the firmware describes.
pub const LAST_READABLE: u64 =
    if cfg!(target_arch = "aarch64") { u64::MAX } else { DIRECTMAP_SIZE - 1 };

/// Whether the kernel can read the whole of `size` bytes at `base`: the region
/// does not wrap, and its last byte is not past LAST_READABLE. The bound is a
/// subtraction rather than a comparison, so on aarch64, where it is u64::MAX,
/// it holds for every byte without a test that can never fail.
pub fn kernel_reads(base: u64, size: u64) -> bool {
    size == 0
        || base.checked_add(size - 1).is_some_and(|last| LAST_READABLE.checked_sub(last).is_some())
}
