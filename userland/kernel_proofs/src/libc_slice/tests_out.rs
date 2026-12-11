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
//! Outputs returned by value: the bytes of the kernel become the value, a
//! refusal becomes `Err`, and each display query puts its out value in the
//! argument the kernel reads it from.

use super::slice::display::*;
use super::slice::out::{out_value, Plain};
use super::syscall::*;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Pair {
    a: u32,
    b: [u8; 4],
}

// SAFETY: Pair is repr(C) of a u32 and a byte array; every bit pattern of
// its 8 bytes is a value.
unsafe impl Plain for Pair {}

#[test]
fn a_value_is_the_bytes_the_kernel_wrote_at_the_named_argument() {
    writes(vec![(2, vec![1, 0, 0, 0, 9, 8, 7, 6])]);
    answer(0);
    let v: Result<Pair, i64> = out_value(N_MK_ARGS, [5, 6, 0, 0, 0, 0], 2);
    assert_eq!(v, Ok(Pair { a: 1, b: [9, 8, 7, 6] }));
    assert_eq!(last().1[..2], [5, 6], "the other arguments as given");
    answer(-19);
    assert_eq!(out_value::<Pair>(N_MK_ARGS, [0; 6], 0), Err(-19));
    answer(0);
    writes(vec![]);
}

#[test]
fn the_display_queries_put_each_out_value_where_the_kernel_reads_it() {
    writes(vec![(1, 1920u32.to_le_bytes().to_vec()), (2, 1080u32.to_le_bytes().to_vec())]);
    assert_eq!(display_size(0), Ok((1920, 1080)));
    assert_eq!(last().1[3..5], [0, 0]);
    writes(vec![(3, 0x00c8_0140u32.to_le_bytes().to_vec())]);
    assert_eq!(display_physical_mm(1), Ok(0x00c8_0140));
    assert_eq!((last().1[0], last().1[4]), (1, 0));
    writes(vec![(4, 2u32.to_le_bytes().to_vec())]);
    answer(-95);
    assert_eq!(display_refusal(0), (-95, 2));
    assert_eq!(last().1[3], 0, "the refusal word is not the size slot");
    assert_eq!(display_size(0), Err(-95));
    answer(0);
    writes(vec![]);
}
