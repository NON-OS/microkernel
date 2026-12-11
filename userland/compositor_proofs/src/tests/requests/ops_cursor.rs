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

//! The three bodies of CURSOR_UPDATE: the 16 bytes of the first version, the second
//! 24 with the counter stamp of the router, the third 32 with the kernel date
//! of the post in nanoseconds. One decoder, each length swept as its own op,
//! so together they hold it to exactly these three.

use super::ops::{b, some, Op};
use crate::requests::pointer;

fn wide(lo: u32, hi: u32) -> u64 {
    lo as u64 | (hi as u64) << 32
}

fn cursor(x: &[u8]) -> Option<Vec<u64>> {
    let c = pointer::cursor_update(x).filter(|_| x.len() == 16)?;
    (c.posted_ticks == 0 && c.posted_ns == 0)
        .then(|| some(&[c.x, c.y, b(c.visible), c.posted_ms]))?
}

fn cursor_v2(x: &[u8]) -> Option<Vec<u64>> {
    let c = pointer::cursor_update(x).filter(|_| x.len() == 24)?;
    (c.posted_ns == 0).then_some(())?;
    Some([some(&[c.x, c.y, b(c.visible), c.posted_ms])?, vec![c.posted_ticks]].concat())
}

fn cursor_v3(x: &[u8]) -> Option<Vec<u64>> {
    let c = pointer::cursor_update(x).filter(|_| x.len() == 32)?;
    Some(
        [some(&[c.x, c.y, b(c.visible), c.posted_ms])?, vec![c.posted_ticks, c.posted_ns]].concat(),
    )
}

pub fn cursor_ops() -> Vec<Op> {
    vec![
        ("cursor_update", 16, &[10, 20, 1, 0], cursor, |w| some(&[w[0], w[1], b(w[2] != 0), w[3]])),
        ("cursor_update v2", 24, &[10, 20, 1, 0, 0, 0], cursor_v2, |w| {
            Some([some(&[w[0], w[1], b(w[2] != 0), w[3]])?, vec![wide(w[4], w[5])]].concat())
        }),
        ("cursor_update v3", 32, &[10, 20, 1, 0, 0, 0, 0, 0], cursor_v3, |w| {
            let stamps = vec![wide(w[4], w[5]), wide(w[6], w[7])];
            Some([some(&[w[0], w[1], b(w[2] != 0), w[3]])?, stamps].concat())
        }),
    ]
}
