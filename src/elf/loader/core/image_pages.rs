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

//! How much memory one image may ask for (NKA-2026-084). A PT_LOAD size
//! was bounded only by the 47-bit address span, so one segment with no file
//! bytes and a p_memsz near 2^46 had the loader take a frame for page after
//! page, under the lock of the loader, until the allocator ran dry for everyone.
//! An image is now refused before any frame is taken when its segments span
//! more than IMAGE_PAGES_MAX pages, or when loading it would leave fewer
//! than FRAME_RESERVE frames free. Pure, so elf_loader_proofs holds it.

/// The most pages all of the PT_LOADs of one image may span: 256 MiB, fourteen
/// times the largest capsule built today (18 MiB).
pub(crate) const IMAGE_PAGES_MAX: u64 = 65_536;
/// Frames a load must leave free: 16 MiB, as the kernel heap keeps its floor.
pub(crate) const FRAME_RESERVE: u64 = 4_096;

/// Whether an image spanning `pages` pages may be loaded while `free`
/// frames are free.
pub(crate) fn image_admitted(pages: u64, free: u64) -> bool {
    pages <= IMAGE_PAGES_MAX && pages.checked_add(FRAME_RESERVE).is_some_and(|need| free >= need)
}
