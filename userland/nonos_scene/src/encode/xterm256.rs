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

/// The nearest xterm-256 entry: the 6x6x6 cube or the 24-step grey ramp,
/// whichever is closer.
pub fn xterm256(c: [u8; 3]) -> u8 {
    const LEVELS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| -> (usize, i32) {
        let mut best = (0, i32::MAX);
        for (i, &l) in LEVELS.iter().enumerate() {
            let d = (l - v as i32).abs();
            if d < best.1 {
                best = (i, d);
            }
        }
        best
    };
    let (r, _) = near(c[0]);
    let (g, _) = near(c[1]);
    let (b, _) = near(c[2]);
    let cube = [LEVELS[r], LEVELS[g], LEVELS[b]];
    let avg = (c[0] as i32 + c[1] as i32 + c[2] as i32) / 3;
    let gi = ((avg - 8).max(0) / 10).min(23);
    let gv = 8 + gi * 10;
    let dist = |a: [i32; 3]| -> i32 { (0..3).map(|k| (a[k] - c[k] as i32).pow(2)).sum() };
    if dist([gv, gv, gv]) < dist(cube) {
        (232 + gi) as u8
    } else {
        (16 + 36 * r + 6 * g + b) as u8
    }
}
