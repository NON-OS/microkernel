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
//! The blocks a direct read covers: every byte asked is inside them and
//! nothing past the end of the file, the run never outgrows the read surface,
//! the blocks of a file tile it exactly, and each is a whole number of
//! sectors but the last.

use crate::blocks::{block_span, blocks, cover, run_span, BLOCK, SURFACE};

const SECTOR: u64 = 512;

fn lens() -> [u64; 7] {
    [1, SECTOR, BLOCK - 1, BLOCK, BLOCK + 1, 3 * BLOCK + 700, 9 * BLOCK]
}

#[test]
fn a_file_s_blocks_tile_it_whole_sectors_but_the_last() {
    for len in lens() {
        let mut next = 0;
        for i in 0..blocks(len) {
            let (at, n) = block_span(i, len);
            assert_eq!(at, next, "block {i} of {len}");
            assert!(n > 0 && n <= BLOCK);
            assert!(n % SECTOR == 0 || at + n == len, "block {i} of {len} ends off a sector");
            next = at + n;
        }
        assert_eq!(next, len);
    }
}

#[test]
fn a_read_s_blocks_hold_its_first_byte_and_fit_the_surface() {
    for len in lens() {
        let offsets = [0, 1, SECTOR, BLOCK - 1, BLOCK, len / 2, len - 1, len, len + 5];
        for offset in offsets {
            for want in [0, 1, 4096, BLOCK, 4 * BLOCK + 3, u64::MAX] {
                let Some((first, count)) = cover(offset, want, len) else {
                    assert!(want == 0 || offset >= len, "{offset} {want} {len}");
                    continue;
                };
                let (at, n) = run_span(first, count, len);
                assert!(at <= offset && offset < at + n, "{offset} not in {at}+{n}");
                assert!(at + n <= len && n <= SURFACE && count >= 1);
                assert_eq!(at % SECTOR, 0, "a run starts on a sector");
                let end = offset.saturating_add(want).min(len);
                if end - at <= SURFACE {
                    assert!(at + n >= end, "the run holds the whole read when it fits");
                }
            }
        }
    }
}
