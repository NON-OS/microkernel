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

//! `insert_at` against `Vec::insert`, the call it stands in for: the same
//! list for every index up to the length, and a panic past it.

use super::run_insert::insert_at;

fn runs(n: u64) -> Vec<(u64, u64)> {
    (0..n).map(|k| (k * 0x10, k * 0x10 + 8)).collect()
}

#[test]
fn every_index_up_to_the_length_matches_vec_insert() {
    for n in 0..12 {
        for at in 0..=n as usize {
            let mut got = runs(n);
            let mut want = runs(n);
            insert_at(&mut got, at, (0xF00, 0xF08));
            want.insert(at, (0xF00, 0xF08));
            assert_eq!(got, want, "length {n}, index {at}");
        }
    }
}

#[test]
#[should_panic]
fn an_index_past_the_length_panics() {
    let mut got = runs(3);
    insert_at(&mut got, 4, (0xF00, 0xF08));
}
