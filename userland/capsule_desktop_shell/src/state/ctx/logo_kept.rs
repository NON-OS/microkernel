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

//! The NØNOS logo scaled to each size it is drawn at, kept between paints.
//! Each pixel of it is the mean of some fourteen by fourteen pixels of the
//! source at the menubar's size, which cost a quarter of a repaint of the
//! chrome when it was worked out again every frame
//! (render/icons/nonos_logo.rs).

use alloc::vec::Vec;

/// Sizes kept: the menubar's and the dock's.
pub const SIZES: usize = 2;

/// One kept size: its width and height, and each pixel's mean colour and
/// alpha, row by row; None where nothing under the pixel is opaque, which
/// leaves the surface as it is.
pub type Scaled = ((u32, u32), Vec<Option<[u8; 4]>>);

#[derive(Default)]
pub struct LogoKept {
    pub kept: Vec<Scaled>,
}
