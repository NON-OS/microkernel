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

//! How a colour lies in one scan-out word, from the loader pixel format
//! (boot handoff `pixel_format`): 8-bit channels as B,G,R,X in memory
//! (BGRX), or R,G,B,X (RGBX); or 10 bits a channel with red highest
//! (XRGB2101010), which an Apple panel left at depth 30 scans out, packed
//! as m1n1 packs it, an 8-bit channel in the top 8 bits of its field.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Packing {
    Bgrx,
    Rgbx,
    Xrgb2101010,
}

impl Packing {
    /// The code of the loader: 0 RGB, 1 BGR, 2 RGBX, 3 BGRX, 4 XRGB2101010.
    pub(crate) fn of(pixel_format: u32) -> Self {
        match pixel_format {
            1 | 3 => Packing::Bgrx,
            4 => Packing::Xrgb2101010,
            _ => Packing::Rgbx,
        }
    }

    pub(crate) fn name(self) -> &'static [u8] {
        match self {
            Packing::Bgrx => b"BGRX",
            Packing::Rgbx => b"RGBX",
            Packing::Xrgb2101010 => b"XRGB2101010",
        }
    }

    /// `0xRRGGBB` as the word the panel scans out.
    pub(crate) fn pack(self, rgb: u32) -> u32 {
        let (r, g, b) = ((rgb >> 16) & 0xff, (rgb >> 8) & 0xff, rgb & 0xff);
        match self {
            Packing::Bgrx => 0xff00_0000 | (r << 16) | (g << 8) | b,
            Packing::Rgbx => 0xff00_0000 | (b << 16) | (g << 8) | r,
            Packing::Xrgb2101010 => (r << 22) | (g << 12) | (b << 2),
        }
    }

    /// A surface pixel, B,G,R,A in memory, rewritten in place as this
    /// packing scans it out: as it is for BGRX, red and blue exchanged for
    /// RGBX (its fourth byte kept, as before), repacked for XRGB2101010.
    pub(crate) fn repack_bgra(self, px: &mut [u8]) {
        if px.len() != 4 {
            return;
        }
        match self {
            Packing::Bgrx => {}
            Packing::Rgbx => px.swap(0, 2),
            Packing::Xrgb2101010 => {
                let rgb = (u32::from(px[2]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[0]);
                px.copy_from_slice(&self.pack(rgb).to_le_bytes());
            }
        }
    }
}
