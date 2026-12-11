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
//! Where things stand on the ground. The world is a grid of tiles cut into
//! square blocks; block positions follow a square spiral out from the
//! centre, so the city grows outward in the order things first happened.
//! The first blocks hold the landmarks; districts take the rest.

/// Tiles along the side of a block: seven plots and a road.
pub const BLOCK: i32 = 8;
/// Plots along the side of a block.
pub const PLOTS: i32 = BLOCK - 1;

/// The landmark blocks, by spiral index.
pub const HALL_BLOCK: u32 = 0;
pub const PLANT_BLOCK: u32 = 1;
pub const KERNEL_BLOCK: u32 = 2;
pub const HARBOUR_BLOCK: u32 = 3;
pub const AGORA_BLOCK: u32 = 4;
/// The spiral index the first district takes.
pub const FIRST_DISTRICT: u32 = 5;

/// The n-th position of a square spiral around (0, 0): 0 is the centre,
/// then east, then counter-clockwise ring by ring.
pub fn spiral(n: u32) -> (i32, i32) {
    if n == 0 {
        return (0, 0);
    }
    // Ring r holds the 8r positions after (2r-1)^2.
    let mut r = 1i64;
    while (2 * r + 1) * (2 * r + 1) <= n as i64 {
        r += 1;
    }
    let k = n as i64 - (2 * r - 1) * (2 * r - 1);
    let side = k / (2 * r);
    let along = k % (2 * r);
    let (x, y) = match side {
        0 => (r, r - 1 - along),
        1 => (r - 1 - along, -r),
        2 => (-r, -r + 1 + along),
        _ => (-r + 1 + along, r),
    };
    (x as i32, y as i32)
}

/// The tile at the north corner of a block.
pub fn block_origin(index: u32) -> (i32, i32) {
    let (bx, by) = spiral(index);
    (bx * BLOCK, by * BLOCK)
}

/// The plot the first building of a block takes, its middle.
pub const FIRST_PLOT: (i32, i32) = (PLOTS / 2, PLOTS / 2);

/// The plot a block n-th building takes: a spiral inside the block, so a
/// district fills from its middle. None once the block is full.
pub fn plot(n: u32) -> Option<(i32, i32)> {
    (n < (PLOTS * PLOTS) as u32).then(|| plot_wrapped(n))
}

/// The n-th plot, counting round the block again past its last.
pub fn plot_wrapped(n: u32) -> (i32, i32) {
    let (x, y) = spiral(n % (PLOTS * PLOTS) as u32);
    (x + FIRST_PLOT.0, y + FIRST_PLOT.1)
}

/// The district a path belongs to: its directory, cut to two components so
/// a deep tree does not scatter into one block per folder.
pub fn district_of(path: &str) -> &str {
    let dir = match path.rfind('/') {
        Some(i) => &path[..i],
        None => return "",
    };
    match dir.match_indices('/').nth(1) {
        Some((i, _)) => &dir[..i],
        None => dir,
    }
}
