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
//! The width of the crew, found on the machine it runs on. A wider crew
//! is not always faster: where waking a worker costs more than the work it
//! takes, as in a guest whose processors are threads of the host, fewer
//! hands finish a round sooner. The poster times its rounds, and a search
//! gives each a width drawn at random, so every width meets the same mix
//! of rounds; the fastest is held, then searched for again, since the load
//! of the machine changes. The width never changes a result: work is
//! split by output, and any thread may run any chunk.

/// Rounds of one search.
pub const SEARCH: u32 = 4096;

/// Rounds at the width found before the next search.
pub const HOLD: u32 = 1 << 18;

/// The most widths a search tries: 16, 8, 4, 2 and 1 threads.
const MOST: usize = 5;

/// The search, with the poster: only the thread posting a round reads or
/// changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tune {
    seed: u64,
    left: u32,
    searching: bool,
    sums: [u64; MOST],
    counts: [u64; MOST],
    pick: usize,
    best: usize,
}

impl Default for Tune {
    fn default() -> Self {
        Tune::new()
    }
}

impl Tune {
    pub const fn new() -> Self {
        Tune {
            seed: 0x9e37_79b9_7f4a_7c15,
            left: SEARCH,
            searching: true,
            sums: [0; MOST],
            counts: [0; MOST],
            pick: 0,
            best: 0,
        }
    }

    /// The workers that take part in the next round, of `hands`.
    pub fn width(&mut self, hands: u32) -> u32 {
        let n = widths(hands) as u64;
        self.pick = if self.searching { (self.draw() % n) as usize } else { self.best };
        cut(hands, self.pick)
    }

    /// Counts the round just run, which took `ticks`; true when a search
    /// has just begun.
    pub fn took(&mut self, ticks: u64) -> bool {
        if self.searching {
            self.sums[self.pick] += ticks;
            self.counts[self.pick] += 1;
        }
        self.left -= 1;
        if self.left != 0 {
            return false;
        }
        self.searching = !self.searching;
        if self.searching {
            self.left = SEARCH;
            self.sums = [0; MOST];
            self.counts = [0; MOST];
        } else {
            self.left = HOLD;
            self.best = self.fastest();
        }
        self.searching
    }

    /// Whether the rounds are a search, rather than held at one width.
    pub fn searching(&self) -> bool {
        self.searching
    }

    /// The width tried with the least ticks a round; the widest of equals.
    fn fastest(&self) -> usize {
        let (s, c) = (|k: usize| self.sums[k] as u128, |k: usize| self.counts[k] as u128);
        let slower = |a: usize, b: usize| s(a) * c(b) > s(b) * c(a);
        let tried = (0..MOST).filter(|&k| self.counts[k] != 0);
        tried.reduce(|best, k| if slower(best, k) { k } else { best }).unwrap_or(0)
    }

    fn draw(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
}

/// How many widths there are for `hands` workers, the poster beside them.
fn widths(hands: u32) -> usize {
    ((32 - (hands + 1).leading_zeros()) as usize).min(MOST)
}

/// The width `k` halvings of the threads below all of them.
fn cut(hands: u32, k: usize) -> u32 {
    ((hands + 1) >> k) - 1
}
