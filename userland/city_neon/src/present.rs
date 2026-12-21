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
//! The lit picture scaled up whole onto the screen, at a zoom of 1, 2 or 4
//! (art bible, section 6), so its pixels stay square; or a picture of its
//! size made from it (the City graded copy), with alternate screen rows
//! dimmed as they are written.

use alloc::vec::Vec;

use super::render::Neon;

impl Neon {
    /// The picture `k` times larger into `px` (`stride` words a row, `w` by
    /// `h`), its top left at (ox, oy).
    pub fn present(
        &self,
        px: &mut [u32],
        stride: usize,
        size: (usize, usize),
        at: (usize, usize),
        k: usize,
    ) {
        self.present_from(&self.out, (px, stride), size, at, k, 256);
    }

    /// As `present`, from `pic`, a picture the size of this one, with every
    /// odd screen row at `odd` of 256 of its brightness (256 leaves it).
    pub fn present_from(
        &self,
        pic: &[u32],
        (px, stride): (&mut [u32], usize),
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
        odd: u32,
    ) {
        let k = k.max(1);
        let (x_end, y_end) = ((ox + self.g.w * k).min(w), (oy + self.g.h * k).min(h));
        if x_end <= ox {
            return;
        }
        // Each picture row is widened once, and dimmed once when a row it
        // covers is odd; then copied to the k screen rows it covers.
        let (mut bright, mut dim) = (alloc::vec![0; x_end - ox], Vec::new());
        for (row, src) in pic.chunks_exact(self.g.w).take(self.g.h).enumerate() {
            let top = oy + row * k;
            if top >= y_end {
                break;
            }
            match k {
                2 => widen::<2>(&mut bright, src),
                3 => widen::<3>(&mut bright, src),
                4 => widen::<4>(&mut bright, src),
                _ => bright.chunks_mut(k).zip(src).for_each(|(run, &c)| run.fill(c)),
            }
            if odd < 256 {
                dim.clear();
                dim.extend(bright.iter().map(|&c| c >> 24 << 24 | darker(c, odd)));
            }
            for y in top..(top + k).min(y_end) {
                let line = if odd < 256 && y % 2 == 1 { &dim } else { &bright };
                let Some(dst) = px.get_mut(y * stride + ox..y * stride + x_end) else { return };
                dst.copy_from_slice(line);
            }
        }
    }
}

/// Each pixel of `src` over `K` pixels of `row`, the last run cut at the
/// end of `row`: the row of indexing by i / K. A run of a size known when
/// compiled is stored whole, where one known only when run is filled a
/// pixel at a time.
fn widen<const K: usize>(row: &mut [u32], src: &[u32]) {
    let whole = row.len() / K;
    let mut runs = row.chunks_exact_mut(K);
    for (run, &c) in (&mut runs).zip(src) {
        run.copy_from_slice(&[c; K]);
    }
    let cut = runs.into_remainder();
    if let (false, Some(&c)) = (cut.is_empty(), src.get(whole)) {
        cut.fill(c);
    }
}

/// `c` colour at `k` of 256 of its brightness, channel by channel.
fn darker(c: u32, k: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}
