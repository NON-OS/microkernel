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

//! The GOP drawing primitives and state, the files of the loader itself, without the
//! firmware half (mode choice, EDID, latching) that needs UEFI.

#[path = "../../../nonos-bootloader/src/display/gop/draw.rs"]
mod draw;

#[path = "../../../nonos-bootloader/src/display/gop/read.rs"]
mod read;

#[path = "../../../nonos-bootloader/src/display/gop/refusal_word.rs"]
mod refusal_word;

#[path = "../../../nonos-bootloader/src/display/gop/state.rs"]
pub mod state;

pub use draw::{clear_screen, draw_rect, fill_rect, hline, put_pixel, vline};
pub use read::get_pixel;
pub use refusal_word::mask_bits;
pub use state::{get_dimensions, get_stride, is_initialized};
