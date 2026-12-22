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
//! The runs of the dirty pixels of a row, each lit or blended on its own
//! (light.rs, relight.rs). A row halos and soft picture are worked only
//! over the columns its runs cover, so a row whose few changed pixels lie
//! far apart, as window flicker across the towers leaves them, is not
//! worked whole between its first change and its last. Runs closer than
//! GAP are one, which works a few clean pixels for one row read fewer. The
//! soft picture is made again over the tiles its exact runs reach (`cells`).

/// Clean pixels between two dirty ones that still leave them one run.
pub const GAP: usize = 24;

/// The runs of `line` true pixels as (first, end), `end` exclusive, those
/// at most `gap` apart one run.
pub fn runs(line: &[bool], gap: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut x = 0;
    core::iter::from_fn(move || {
        let lo = x + line[x..].iter().position(|&d| d)?;
        let mut hi = lo + 1;
        while let Some(next) = line[hi..].iter().take(gap + 1).position(|&d| d) {
            hi += next + 1;
        }
        x = hi;
        Some((lo, hi))
    })
}

/// The halved pixels those of (the soft picture) under the dirty pixels of a frame
/// `w` wide, enough of them for `layer_part::tiles` to hit every tile any
/// would: each exact run first and last, and one every tile between, so
/// no two in a run lie more than a tile apart. One for each dirty pixel
/// gave the same tiles, a pixel at a time.
pub fn cells(dirty: &[bool], w: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let step = 2 * super::layer_part::TILE;
    (0..dirty.len() / w.max(1)).flat_map(move |y| {
        runs(&dirty[y * w..(y + 1) * w], 0).flat_map(move |(lo, hi)| {
            (lo..hi).step_by(step).chain(core::iter::once(hi - 1)).map(move |x| (x / 2, y / 2))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{runs, GAP};
    use alloc::vec::Vec;

    /// Dirty pixels at `at` on a line `w` long, as runs at `gap`.
    fn of(w: usize, at: &[usize], gap: usize) -> Vec<(usize, usize)> {
        let mut line = alloc::vec![false; w];
        at.iter().for_each(|&x| line[x] = true);
        runs(&line, gap).collect()
    }

    #[test]
    fn two_dirty_pixels_gap_clean_apart_are_one_run_and_one_more_are_two() {
        assert_eq!(of(100, &[3, 4 + GAP], GAP), [(3, 5 + GAP)], "GAP clean pixels between");
        assert_eq!(of(100, &[3, 5 + GAP], GAP), [(3, 4), (5 + GAP, 6 + GAP)], "one more");
        assert_eq!(of(10, &[2, 3, 7], 0), [(2, 4), (7, 8)], "at no gap, only touching ones join");
        assert_eq!(of(10, &[], GAP), [], "a clean line has no runs");
    }
}
