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

//! The arithmetic of `MkToolchainRead`: the ranges it serves, the pieces a
//! range over chunks makes, and the sectors a run of a bundle lies in.

use super::read_rule::{chunks, keep, piece, place, range, Piece, Place, CHUNK, MAX_READ};

#[test]
fn a_range_inside_the_body_is_served_and_any_other_is_einval() {
    assert_eq!(range(100, 0, 100), Some(0..100));
    assert_eq!(range(100, 99, 1), Some(99..100));
    assert_eq!(range(100, 0, 0), None, "nothing asked");
    assert_eq!(range(100, 100, 1), None, "a read past the body");
    assert_eq!(range(100, 50, 51), None, "a read that ends past the body");
    assert_eq!(range(u64::MAX, u64::MAX, 1), None, "an end past 64 bits");
    assert_eq!(range(u64::MAX, 0, MAX_READ), Some(0..MAX_READ));
    assert_eq!(range(u64::MAX, 0, MAX_READ + 1), None, "more than 1 MiB");
}

#[test]
fn a_range_over_two_chunks_is_two_pieces_that_tile_the_answer() {
    let want = CHUNK - 10..CHUNK + 20;
    assert_eq!(chunks(&want), 0..2);
    let a = piece(&want, 0).expect("chunk 0 touches");
    let b = piece(&want, 1).expect("chunk 1 touches");
    let first = usize::try_from(CHUNK).expect("fits") - 10;
    assert_eq!(a, Piece { chunk: 0, from: first, to: first + 10, at: 0 });
    assert_eq!(b, Piece { chunk: 1, from: 0, to: 20, at: 10 });
    assert_eq!(piece(&want, 2), None);
    assert_eq!(piece(&want, u64::MAX), None, "a chunk past 64 bits");
    assert_eq!(piece(&(0..30), 1 << 48), None, "a chunk whose start wraps to 0");
}

#[test]
fn every_range_is_covered_once_by_its_pieces() {
    for start in [0, 1, CHUNK - 1, CHUNK, 3 * CHUNK + 7] {
        for len in [1, 2, CHUNK, CHUNK + 1, MAX_READ] {
            let want = start..start + len;
            let mut next = 0usize;
            for c in chunks(&want) {
                let p = piece(&want, c).expect("a chunk of the range touches it");
                assert_eq!(p.at, next, "a gap or an overlap at chunk {c}");
                assert!(p.from < p.to && p.to <= CHUNK as usize);
                next += p.to - p.from;
            }
            assert_eq!(next as u64, len);
        }
    }
}

#[test]
fn a_run_lies_in_the_sectors_that_cover_it_and_never_past_the_partition() {
    let run = 10..1000;
    let at = place(100, 8, 4096 - 512 * 7, &run);
    assert_eq!(at, Some(Place { lba: 101, skip: 10, sectors: 2 }));
    assert_eq!(place(100, 8, 0, &(0..4096)), Some(Place { lba: 100, skip: 0, sectors: 8 }));
    assert_eq!(place(100, 8, 0, &(0..4097)), None, "one byte past the partition");
    assert_eq!(place(100, 8, 0, &(5..5)), None, "an empty run");
    assert_eq!(place(100, u64::MAX, u64::MAX, &(0..1)), None, "a start past 64 bits");
    assert_eq!(place(u64::MAX, 8, 512, &(0..1)), None, "a sector past 64 bits");
    assert_eq!(place(0, u64::MAX, 0, &(0..1)), None, "a partition past 64 bits");
}

#[test]
fn each_step_keeps_the_bytes_of_the_run_alone() {
    assert_eq!(keep(10, 100, &(0..512)), Some(10..110));
    assert_eq!(keep(10, 1000, &(0..512)), Some(10..512));
    assert_eq!(keep(10, 1000, &(512..1024)), Some(0..498));
    assert_eq!(keep(10, 100, &(512..1024)), Some(0..0));
    assert_eq!(keep(usize::MAX, 1, &(0..512)), None);
}
