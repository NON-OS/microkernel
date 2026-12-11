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
//! The recent cache under random keeps and asks, least recently used and
//! weighed by use alike: what it holds never passes its budget and is the
//! sum of what it keeps, every ask is a hit or a miss, and an expert just
//! kept is held unless it alone is over the budget.

use crate::rng::Rng;
use tide_engine::tide::{Recent, SpanBuf};

fn buf(n: usize) -> Vec<SpanBuf> {
    vec![SpanBuf { base: 0, bytes: vec![0; n], start: 0, len: n }]
}

fn run(mut r: Recent, budget: u64, seed: u64) {
    let mut rng = Rng(seed);
    let (mut asks, mut kept_bytes) = (0u64, std::collections::HashMap::new());
    for _ in 0..4000 {
        let (layer, expert) = ((rng.next() % 4) as usize, (rng.next() % 32) as usize);
        if rng.next().is_multiple_of(3) {
            let n = 1 + (rng.next() % (budget / 3 + 2)) as usize;
            let was = r.holds(layer, expert);
            r.keep(layer, expert, buf(n));
            if !was && n as u64 <= budget {
                assert!(r.holds(layer, expert), "kept just now, {n} of {budget}");
                kept_bytes.insert((layer, expert), n as u64);
            }
        } else {
            asks += 1;
            r.ask(layer, expert);
        }
        assert!(r.held() <= budget, "{} held of {budget}", r.held());
        let sum: u64 = kept_bytes.iter().filter(|(k, _)| r.holds(k.0, k.1)).map(|(_, b)| b).sum();
        assert_eq!(r.held(), sum, "held is the sum of what is kept");
    }
    assert_eq!(r.hits + r.misses, asks);
}

#[test]
fn random_keeps_and_asks_keep_the_cache_whole() {
    for seed in 1..6 {
        for budget in [0u64, 50, 300, 1000] {
            run(Recent::new(budget), budget, seed);
            run(Recent::new(budget).frequent(3), budget, seed);
        }
    }
}
