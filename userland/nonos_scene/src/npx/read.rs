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

use alloc::vec::Vec;

use super::{Bad, Image};

impl Image {
    /// Decode an .npx, checking every index against the palette.
    pub fn read(b: &[u8]) -> Result<Image, Bad> {
        if b.get(..4) != Some(&b"NPX1"[..]) {
            return Err(Bad::Magic);
        }
        let byte = |k: usize| b.get(k).copied().ok_or(Bad::Short);
        let word = |k: usize| -> Result<usize, Bad> {
            Ok(byte(k)? as usize | (byte(k + 1)? as usize) << 8)
        };
        let (w, h, frames, n) = (word(4)?, word(6)?, byte(8)? as usize, byte(9)? as usize);
        let rgb = b.get(10..10 + 3 * n).ok_or(Bad::Short)?;
        let pal: Vec<[u8; 3]> = rgb.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
        let mut k = 10 + 3 * n;
        let dark = match byte(k)? {
            0 => Vec::new(),
            _ => b.get(k + 1..k + 1 + n).ok_or(Bad::Short)?.to_vec(),
        };
        k += 1 + dark.len();
        let mut idx = Vec::with_capacity(w * h);
        for pair in b[k..].chunks(2) {
            let [run, i] = pair else { return Err(Bad::Short) };
            idx.extend(core::iter::repeat_n(*i, *run as usize));
        }
        if frames == 0 || idx.len() != w * h || w % frames != 0 {
            return Err(Bad::Size);
        }
        let colours = n > 0;
        let past = |i: u8| colours && i as usize > n;
        if idx.iter().any(|&i| past(i)) || dark.iter().any(|&i| i == 0 || past(i)) {
            return Err(Bad::Index);
        }
        Ok(Image { w, h, frames, pal, dark, idx })
    }
}
