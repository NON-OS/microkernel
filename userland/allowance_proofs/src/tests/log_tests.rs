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

//! The refusal log keeps the newest 64, each with a number that only grows.

use nonos_allowance::log::KEPT;
use nonos_allowance::{Log, Refusal};

#[test]
fn the_log_keeps_the_newest_and_numbers_them() {
    let mut log = Log::default();
    for i in 0..100u32 {
        log.record([0; 32], [0; 20], u128::from(i), Refusal::OverLimit);
    }
    let numbers: Vec<u32> = log.iter().map(|r| r.number).collect();
    assert_eq!(numbers.len(), KEPT);
    assert_eq!(numbers, (36..100).collect::<Vec<_>>());
    assert!(log.iter().all(|r| r.amount == u128::from(r.number)));
}
