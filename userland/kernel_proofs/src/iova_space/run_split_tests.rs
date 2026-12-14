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

//! `split_by_start` against `partition_point`, the call it stands in for:
//! the same index for every start around every run of sorted lists.

use super::run_split::split_by_start;

fn runs(n: u64) -> Vec<(u64, u64)> {
    (0..n).map(|k| (k * 0x10, k * 0x10 + 8)).collect()
}

#[test]
fn every_start_matches_partition_point() {
    for n in 0..12 {
        let list = runs(n);
        for start in 0..n * 0x10 + 0x20 {
            let want = list.partition_point(|&(s, _)| s < start);
            assert_eq!(split_by_start(&list, start), want, "length {n}, start {start}");
        }
    }
}

#[test]
fn equal_starts_split_before_the_first() {
    let list = [(0, 1), (4, 5), (4, 6), (4, 7), (9, 10)];
    assert_eq!(split_by_start(&list, 4), 1);
    assert_eq!(split_by_start(&list, 5), 4);
}
