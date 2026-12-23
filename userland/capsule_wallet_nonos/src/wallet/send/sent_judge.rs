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
//! What the payments still waiting hold back, and judging each reading.

use super::*;

impl Ledger {
    /// The hashes whose fate the chain may still change, oldest first.
    pub fn open(&self, chain: u64, from: &[u8; 20]) -> Vec<[u8; 32]> {
        self.of(chain, from).filter(|s| s.fate.open()).map(|s| s.hash).collect()
    }

    /// The next once-only address whose sends the chain may still change, after
    /// `last` in turn, and their hashes.
    pub fn open_once(
        &self,
        chain: u64,
        from: &[u8; 20],
        last: [u8; 20],
    ) -> Option<([u8; 20], Vec<[u8; 32]>)> {
        let mine = |s: &&Sent| s.chain == chain && s.from == *from && s.fate.open();
        let all = || self.list.iter().filter(mine).filter_map(|s| Some((s.signer?, s.hash)));
        let next = all().map(|a| a.0).filter(|a| *a > last).min();
        let at = next.or_else(|| all().map(|a| a.0).min())?;
        Some((at, all().filter(|a| a.0 == at).map(|a| a.1).collect()))
    }

    /// What waiting payments may still take, in ETH and in `asset`: held
    /// back from the balance, since the balance read does not count them.
    pub fn held(&self, chain: u64, from: &[u8; 20], asset: u8) -> (u128, u128) {
        self.of(chain, from).filter(|s| s.fate == Fate::Waiting).fold((0, 0), |(e, t), s| {
            let token = match s.token {
                Some((a, n)) if a == asset => n,
                _ => 0,
            };
            (e.saturating_add(s.eth_cost), t.saturating_add(token))
        })
    }

    /// Whether a broadcast that broke off, on this network and account, may
    /// still land: one sent under `hold_ms` ago that no reading has settled.
    /// A new transaction waits for it, so none is built behind a nonce that
    /// may never be used.
    pub fn unknown_waiting(&self, chain: u64, from: &[u8; 20], now: i64, hold_ms: i64) -> bool {
        self.of(chain, from).any(|s| {
            s.word != Word::Taken
                && s.fate == Fate::Waiting
                && now.saturating_sub(s.at_ms) < hold_ms
        })
    }

    /// The host whose reading alone says a payment waiting on this network
    /// and account never lands: the next reading is asked of another one.
    pub fn doubted(&self, chain: u64, from: &[u8; 20]) -> Option<&'static str> {
        self.doubted_of(&self.open(chain, from))
    }

    /// The same for the sends `hashes`.
    pub fn doubted_of(&self, hashes: &[[u8; 32]]) -> Option<&'static str> {
        self.doubts.iter().find(|(h, _)| hashes.contains(h)).map(|(_, by)| *by)
    }

    /// The broadcast of `hash` ended with `word`, or None when it did not
    /// go. True when that changed the row.
    pub fn answered(&mut self, hash: &[u8; 32], word: Option<Word>) -> bool {
        let Some(s) = self.list.iter_mut().find(|s| s.hash == *hash) else { return false };
        let was = *s;
        match word {
            Some(word) => s.word = word,
            /* A reading that found it in a block knows better. */
            None if s.fate == Fate::Waiting => s.fate = Fate::NotSent,
            None => {}
        }
        *s != was
    }

    pub fn get(&self, hash: &[u8; 32]) -> Option<&Sent> {
        self.list.iter().find(|s| s.hash == *hash)
    }

    /// Take a reading for `hash` at `now`. Returns the fate when it changed.
    pub fn judge(&mut self, hash: &[u8; 32], r: Reading, now: i64) -> Option<Fate> {
        let s = self.list.iter_mut().find(|s| s.hash == *hash)?;
        if !s.fate.open() {
            return None;
        }
        let used = r.receipt.is_none() && r.latest > s.nonce;
        s.misses = if used { s.misses.saturating_add(1) } else { 0 };
        let next = fate(s, r, now);
        /* That it never lands is the word of one host until another says it. */
        let said = self.doubts.iter().find(|(h, _)| h == hash).map(|(_, by)| *by);
        self.doubts.retain(|(h, _)| h != hash);
        if matches!(next, Fate::Dropped | Fate::Replaced) && said.is_none_or(|by| by == r.host) {
            self.doubts.push((*hash, r.host));
            return None;
        }
        (next != s.fate).then(|| {
            s.fate = next;
            next
        })
    }
}
