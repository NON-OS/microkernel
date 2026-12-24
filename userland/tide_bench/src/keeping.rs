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
//! What a streamed run keeps in memory, from its words after "streamed".

use crate::direct::Direct;
use std::cell::{Cell, RefCell};
use tide_engine::tide::{Chain, Held, Hooks, Plan, Prefetch, Recent};

/// What a streamed run keeps in memory: whole units held (`held=<MiB>`)
/// and routed experts kept across waves (`cache=<MiB>`), predicted and
/// read ahead with `predict`, weighed by use with `lfu=<half-life>`; its
/// waves chained, each reading the first unit of the next in its head, and
/// read `reach=<n>` units ahead of the one computed.
pub struct Keeping {
    pub held: Option<Held>,
    pub recent: Option<RefCell<Recent>>,
    chain: Cell<Chain>,
    waves: Cell<usize>,
    reach: usize,
}

/// The MiB a `<key>=<MiB>` word among `words` names, as bytes.
fn mib(words: &[String], key: &str) -> Result<Option<u64>, String> {
    let word = words.iter().find_map(|w| w.strip_prefix(key)?.strip_prefix('='));
    word.map(|m| m.parse::<u64>().map(|m| m << 20).map_err(|_| format!("{key}: not a number: {m}")))
        .transpose()
}

impl Keeping {
    /// From `words`, the units held read from `io` now.
    pub fn from_words(words: &[String], plan: &Plan, io: &mut Direct) -> Result<Keeping, String> {
        let held = match mib(words, "held")? {
            Some(b) => Some(Held::load(plan, io, b).map_err(|e| format!("held: {e:?}"))?),
            None => None,
        };
        let predict = words.iter().any(|w| w == "predict");
        // lfu=<half-life>: weigh how often as well as how lately.
        let lfu = words.iter().find_map(|w| w.strip_prefix("lfu="));
        let lfu = lfu.map(|h| h.parse::<u64>().map_err(|_| format!("lfu: not a number: {h}")));
        let lfu = lfu.transpose()?;
        let recent = mib(words, "cache")?.map(|b| {
            let r = if predict { Recent::new(b).predicting() } else { Recent::new(b) };
            match lfu {
                Some(h) => r.frequent(h),
                None => r,
            }
        });
        let reach = words.iter().find_map(|w| w.strip_prefix("reach="));
        let reach =
            reach.map(|r| r.parse::<usize>().map_err(|_| format!("reach: not a number: {r}")));
        let reach = reach.transpose()?.unwrap_or(1);
        let (chain, waves) = (Cell::new(Chain::default()), Cell::new(0));
        Ok(Keeping { held, recent: recent.map(RefCell::new), chain, waves, reach })
    }

    pub fn hooks(&self) -> Hooks<'_> {
        let (held, recent, chain) = (self.held.as_ref(), self.recent.as_ref(), Some(&self.chain));
        Hooks { held, recent, chain, reach: self.reach, ..Hooks::default() }
    }

    /// Called before each of `n` waves: all but the last read ahead into
    /// the next, so nothing is read that no wave takes.
    pub fn next_wave(&self, n: usize) {
        let k = self.waves.get().saturating_add(1);
        self.waves.set(k);
        self.chain.set(Chain { more: k < n, ..self.chain.get() });
    }

    /// What was kept and read, after a run on `io`: how long the tide
    /// waited for the drive, and how full the reader kept it.
    pub fn said(&self, io: &Direct) -> String {
        let (read, waited, (idle, depth)) = (io.bytes_read(), io.waited(), io.flight());
        let held = self.held.as_ref().map_or((0, 0), |h| (h.count(), h.bytes() >> 20));
        let mut out = format!("units held {} ({} MiB); read {} MiB", held.0, held.1, read >> 20);
        if let Some(r) = &self.recent {
            let r = r.borrow();
            out += &format!(
                "; experts kept {} MiB: {} hits, {} misses; {} predicted, {} used",
                r.held() >> 20,
                r.hits,
                r.misses,
                r.predicted,
                r.predicted_used
            );
        }
        out + &format!(
            "; waited {waited:.2} s for the drive; idle {idle:.2} s, {depth:.1} in flight"
        )
    }
}
