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

//! A get_or_init that loses the race to the set of another thread must not read
//! the value before that set has written it whole.

use std::sync::Barrier;
use std::thread;

use super::cell::OnceLock;

const WORDS: usize = 1 << 14;
const RACES: usize = 200;
const THREADS: usize = 8;

fn whole(v: &[u64; WORDS], round: u64) -> bool {
    v.iter().all(|&w| w == round)
}

#[test]
fn a_loser_reads_only_the_finished_value() {
    // The value of each round differs, so memory a past round left in the
    // the place of the cell never passes for those of this round.
    for round in 1..=RACES as u64 {
        let cell: Box<OnceLock<[u64; WORDS]>> = Box::new(OnceLock::new());
        let gate = Barrier::new(THREADS);
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| {
                    gate.wait();
                    let v = cell.get_or_init(|| [round; WORDS]);
                    assert!(whole(v, round), "read before the winning set finished");
                });
            }
        });
        assert!(whole(cell.get().expect("set by the race"), round));
    }
}

#[test]
fn set_after_full_hands_the_value_back() {
    let cell = OnceLock::new();
    assert_eq!(cell.set(1u8), Ok(()));
    assert_eq!(cell.set(2u8), Err(2));
    assert_eq!(*cell.get_or_init(|| 3), 1);
}
