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
        /* The runs are counted before any pixel is written, so the image
         * is made once at its size, clear, and only the runs of a colour are
         * filled; each run's index is checked once, as every pixel of it has
         * that index, and a run of none has no pixel to check. */
        let runs = &b[k..];
        if runs.len() % 2 == 1 {
            return Err(Bad::Short);
        }
        let len: usize = runs.chunks_exact(2).map(|p| p[0] as usize).sum();
        if frames == 0 || len != w * h || w % frames != 0 {
            return Err(Bad::Size);
        }
        let colours = n > 0;
        let past = |i: u8| colours && i as usize > n;
        let (mut idx, mut at, mut bad) = (alloc::vec![0u8; len], 0, false);
        for p in runs.chunks_exact(2) {
            let (run, i) = (p[0] as usize, p[1]);
            bad |= run != 0 && past(i);
            if i != 0 {
                idx[at..at + run].fill(i);
            }
            at += run;
        }
        if bad || dark.iter().any(|&i| i == 0 || past(i)) {
            return Err(Bad::Index);
        }
        Ok(Image { w, h, frames, pal, dark, idx })
    }
}
