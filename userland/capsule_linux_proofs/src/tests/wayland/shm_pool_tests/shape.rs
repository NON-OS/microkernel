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

//! A buffer is read only at its own shape inside its pool: never sheared,
//! never past its pool or MAX_SIDE.

use crate::shm_fit::{fits, read_len, MAX_SIDE};
use crate::tests::random::Regs;

/// The frame Telegram showed: a buffer whose rows are read at a stride under
/// its width, every row shifted from the one above. Never read.
#[test]
fn a_sheared_buffer_is_not_read() {
    let size = 800 * 600 * 4;
    assert_eq!(read_len(0, 800, 600, 3200, size), Some(size));
    assert_eq!(read_len(0, 801, 600, 3200, size), None, "stride under its width");
    assert_eq!(read_len(0, 800, 600, 3199, size), None);
    assert_eq!(read_len(0, 800, 600, 0, size), None);
}

/// A buffer past its pool, made so or left so by a pool that shrank, and
/// one longer than MAX_SIDE: never read.
#[test]
fn an_oversized_buffer_is_not_read() {
    let size = 800 * 600 * 4;
    assert_eq!(read_len(4, 800, 600, 3200, size), None, "four bytes past");
    assert_eq!(read_len(0, 800, 601, 3200, size), None);
    assert_eq!(read_len(0, 800, 600, 3200, size - 1), None, "its pool shrank");
    assert_eq!(read_len(u64::MAX - 2, 1, 1, 4, u64::MAX), None, "an offset that wraps");
    let side = MAX_SIDE as u32 + 1;
    assert_eq!(read_len(0, side, 1, side * 4, u64::MAX), None);
    assert_eq!(read_len(0, 1, side, 4, u64::MAX), None);
    assert_eq!(read_len(0, u32::MAX, u32::MAX, u32::MAX, u64::MAX), None);
}

/// Over any buffer and pool: a read is the stride times of the buffer its
/// height, its rows as wide as its width at least, inside the pool.
#[test]
fn every_read_is_the_buffers_own_shape_inside_its_pool() {
    let mut r = Regs::new(0x00C0_FFEE);
    for _ in 0..200_000 {
        let (w, h) = (r.small(20_000) as u32, r.small(20_000) as u32);
        let stride = match r.small(2) {
            0 => w.wrapping_mul(4).wrapping_add(r.small(64) as u32),
            _ => r.arg() as u32,
        };
        let (offset, size) = (r.small(1 << 20), r.small(1 << 32));
        if let Some(n) = read_len(offset, w, h, stride, size) {
            assert!(w > 0 && h > 0 && u64::from(w) <= MAX_SIDE && u64::from(h) <= MAX_SIDE);
            assert!(u64::from(stride) >= u64::from(w) * 4, "{w} {stride}");
            assert_eq!(n, u64::from(stride) * u64::from(h));
            assert!(offset + n <= size);
            assert!(fits(offset, w.into(), h.into(), stride.into(), size));
        }
    }
}
