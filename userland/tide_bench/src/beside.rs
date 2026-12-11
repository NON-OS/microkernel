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
//! What tide-chat measures: agents' waves run to the end, and a chat
//! token times kept as they come.

use crate::{asks, prompts};
use std::cell::RefCell;
use std::time::Instant;
use tide_abi::KvBits;
use tide_engine::engine::{Engine, Runner};

/// `n` agents each asking `want` greedy tokens, run to the end on
/// `runner`; their tokens per second.
pub fn agents(runner: &mut dyn Runner, e: &mut Engine, n: usize, want: u32) -> Result<f64, String> {
    let (_, tokens, last) = prompts::prefill(n);
    let mut start = 0;
    for end in last {
        let s =
            e.open_session(asks::session(KvBits::Q8, [0; 32], 0)).map_err(|e| format!("{e}"))?;
        e.submit(s, asks::greedy(&tokens[start..=end], want)).map_err(|e| format!("{e}"))?;
        start = end + 1;
    }
    // A wave carries at most 64 rows, so the prompts take several waves
    // and no layer runs long while the chat waits.
    e.set_rows_per_wave(64);
    let (t, mut made) = (Instant::now(), 0);
    while e.status(0).sessions_active > 0 {
        made += e.step(runner, None, n).map_err(|err| format!("{err:?}"))?;
    }
    Ok(made as f64 / t.elapsed().as_secs_f64())
}

/// The instants the tokens of a chat arrived.
#[derive(Default)]
pub struct Stamps(RefCell<Vec<Instant>>);

impl Stamps {
    pub fn add(&self, tokens: usize) {
        self.0.borrow_mut().extend((0..tokens).map(|_| Instant::now()));
    }

    pub fn clear(&self) {
        self.0.borrow_mut().clear()
    }

    /// The tokens, the time of the first one after `t0`, and the mean gap after.
    pub fn report(&self, what: &str, t0: Instant) -> String {
        let s = self.0.borrow();
        let per = s.windows(2).map(|w| (w[1] - w[0]).as_secs_f64()).sum::<f64>()
            / (s.len().max(2) - 1) as f64;
        let first = s.first().map_or(0.0, |f| (*f - t0).as_secs_f64());
        format!(
            "chat {what}: {} tokens, first after {:.0} ms, then {:.0} ms each",
            s.len(),
            first * 1e3,
            per * 1e3
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Stamps;
    use std::time::Instant;

    #[test]
    fn a_report_counts_the_tokens() {
        let s = Stamps::default();
        let t0 = Instant::now();
        assert!(s.report("none", t0).starts_with("chat none: 0 tokens"));
        s.add(3);
        assert!(s.report("three", t0).starts_with("chat three: 3 tokens"));
        s.clear();
        assert!(s.report("again", t0).starts_with("chat again: 0 tokens"));
    }
}
