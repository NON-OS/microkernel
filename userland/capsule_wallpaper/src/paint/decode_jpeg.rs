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

//! A wallpaper decoded into a buffer of its own size, read from its header.
//! The buffer is asked of the heap, not taken: a heap that refuses leaves
//! no picture (the ink stays on the backing) where a refusal used to end
//! the service.

use alloc::vec::Vec;

use nonos_toolkit::image::jpeg::{decode_jpeg_argb8888, parse_jpeg_header};
use nonos_toolkit::types::ImageSize;

const MAX_PIXELS: usize = 1920 * 1080;
const MAX_DIM: u32 = 4096;
const MIN_JPEG: usize = 4;

pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

pub fn decode_jpeg(input: &[u8]) -> Option<DecodedImage> {
    decode_jpeg_with(input, zeroed)
}

/// `input` decoded into the buffer `reserve` gives for its pixel count:
/// None when the header is not one of a picture this takes, when `reserve`
/// gives none, or when the decode fails.
pub fn decode_jpeg_with(
    input: &[u8],
    reserve: impl FnOnce(usize) -> Option<Vec<u32>>,
) -> Option<DecodedImage> {
    if input.len() < MIN_JPEG || input[0] != 0xFF || input[1] != 0xD8 {
        return None;
    }
    let (said, _) = parse_jpeg_header(input).ok()?;
    let count = fits(said)?;
    let mut pixels = reserve(count)?;
    let size: ImageSize = decode_jpeg_argb8888(input, &mut pixels).ok()?;
    if size.width != said.width || size.height != said.height {
        return None;
    }
    Some(DecodedImage { width: size.width, height: size.height, pixels })
}

/// The pixel count of a picture of `size`, if this takes it.
fn fits(size: ImageSize) -> Option<usize> {
    if size.width == 0 || size.height == 0 || size.width > MAX_DIM || size.height > MAX_DIM {
        return None;
    }
    let count = (size.width as usize).checked_mul(size.height as usize)?;
    (count <= MAX_PIXELS).then_some(count)
}

/// `count` zeroed pixels, or None when the heap refuses them.
pub fn zeroed(count: usize) -> Option<Vec<u32>> {
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(count).ok()?;
    pixels.resize(count, 0);
    Some(pixels)
}
