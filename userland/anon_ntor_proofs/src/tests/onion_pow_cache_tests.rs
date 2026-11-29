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

//! The descriptor cache keeps a service's puzzle until its seed expires.

use super::{arr, DESC, NOW};
use crate::onion::cache::{CacheKey, DescCache};
use crate::onion::desc::{decode, IntroPoint};
use crate::onion::pow::PowParams;

fn point() -> IntroPoint {
    let blinded = arr("03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8");
    decode(DESC, &blinded, &[0x55; 32], NOW, |_| None).unwrap().intro_points.remove(0)
}

#[test]
fn the_cache_keeps_the_puzzle_and_refetches_when_its_seed_expires() {
    let mut c = DescCache::default();
    let key = CacheKey { identity: [1; 32], blinded: [2; 32], period: 7 };
    let pow = PowParams { seed: [3; 32], suggested_effort: 50, expires: 5000 };
    assert!(c.insert(key, 1, 10_000, 0, alloc::vec![point()], Some(pow)));
    assert_eq!(c.get(&[2; 32], 7, 5000).unwrap().1, Some(pow));
    assert!(c.get(&[2; 32], 7, 5001).is_none(), "a stale seed makes the entry a miss");
    let key2 = CacheKey { identity: [4; 32], blinded: [5; 32], period: 7 };
    assert!(c.insert(key2, 1, 10_000, 0, alloc::vec![point()], None));
    assert_eq!(c.get(&[5; 32], 7, 9999).unwrap().1, None);
}
