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

//! Hostile IDENTIFY blocks: whatever 512 bytes a drive answers, the driver
//! either refuses the disk or serves a count that obeys every rule, and no
//! word outside the ones the rule names moves the answer.

use crate::identity::{capacity, Refusal};
use crate::identity_hostile::{hostile_block, rounds, rule, seeded, xorshift, NAMED};
use crate::identity_tests::LBA48_LIMIT;

#[test]
fn a_hostile_block_is_refused_or_served_by_every_rule() {
    let (mut served, mut no48, mut sector, mut empty, mut past) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for seed in 1..rounds(200_000) {
        let mut s = seeded(seed);
        let w = hostile_block(&mut s);
        let got = capacity(&w);
        assert_eq!(got, rule(&w), "seed {seed}");
        match got {
            Ok(n) => {
                assert!(n >= 1, "seed {seed}: a served disk has a sector");
                assert!(n < LBA48_LIMIT, "seed {seed}: every served LBA fits a FIS");
                served += 1;
            }
            Err(Refusal::No48BitAddress) => no48 += 1,
            Err(Refusal::SectorSize) => sector += 1,
            Err(Refusal::NoCapacity) => empty += 1,
            Err(Refusal::PastLba48) => past += 1,
        }
    }
    if !cfg!(miri) {
        let reached = [
            (served, "served"),
            (no48, "no 48-bit"),
            (sector, "sector size"),
            (empty, "empty"),
            (past, "past 2^48"),
        ];
        for (count, what) in reached {
            assert!(count > 1_000, "the generator reached {what} only {count} times");
        }
    }
}

#[test]
fn words_the_rule_does_not_name_never_change_the_answer() {
    for seed in 1..rounds(50_000) {
        let mut s = seeded(seed);
        let w = hostile_block(&mut s);
        let mut scrambled = w;
        for (i, x) in scrambled.iter_mut().enumerate() {
            if !NAMED.contains(&i) {
                *x = xorshift(&mut s) as u16;
            }
        }
        assert_eq!(capacity(&scrambled), capacity(&w), "seed {seed}");
    }
}
