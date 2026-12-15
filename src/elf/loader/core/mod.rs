// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The ELF loader core: header parsing, entry check, image and segment
//! mapping, writable ranges, relative relocations and RELRO enforcement.

mod entry;
mod image_pages;
mod load_segment;
mod loader;
mod map_image;
mod parse_header;
mod rela_table;
mod relocate;
mod relro;
mod writable;
mod writable_ranges;

pub(crate) use image_pages::FRAME_RESERVE;
pub use loader::ElfLoader;
#[cfg(feature = "nonos-capsule-attack")]
pub(crate) use loader::DEFAULT_PIE_BASE;
#[cfg(feature = "nonos-capsule-attack")]
pub(crate) use relocate::R_NATIVE_RELATIVE;
