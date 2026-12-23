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
//! Recording a payment, and the nonce the next one takes.

use super::*;

impl Ledger {
    pub fn record(&mut self, sent: Sent) {
        self.list.retain(|s| s.hash != sent.hash);
        self.list.push(sent);
        self.cut();
        let list = &self.list;
        self.doubts.retain(|(h, _)| list.iter().any(|s| s.hash == *h && s.fate.open()));
    }

    /* The oldest settled entries go while there are more than are kept. */
    fn cut(&mut self) {
        let mut over = self.list.len().saturating_sub(SENT_MAX);
        let before = self.list.len();
        self.list.retain(|s| {
            let goes = over > 0 && !s.fate.open();
            over -= usize::from(goes);
            !goes
        });
        self.dropped = self.dropped.saturating_add((before - self.list.len()) as u32);
    }

    /// Take back what an earlier boot sent, `rows` oldest first, before what
    /// this one sent. A waiting one is followed again, and dated on this
    /// boot's uptime, `now_ms`, from its day and today's, `now_s`.
    pub fn restore(&mut self, rows: Vec<(Sent, bool)>, now_ms: i64, now_s: u64) {
        let mut list = Vec::with_capacity(rows.len() + self.list.len());
        for (mut s, publisher) in rows {
            if self.get(&s.hash).is_some() {
                continue;
            }
            let day = s.at_s.filter(|d| *d != 0 && now_s != 0);
            let ago = day.map_or(0, |d| now_s.saturating_sub(d)).min(i64::MAX as u64 / 2000);
            s.at_ms = now_ms.saturating_sub(ago as i64 * 1000);
            /* The wallet stopped before the answer: the chain is asked. */
            if s.word == Word::Sending {
                s.word = Word::Unknown;
            }
            if publisher && !self.publisher.contains(&s.hash) {
                self.publisher.push(s.hash);
            }
            list.push(s);
        }
        list.append(&mut self.list);
        self.list = list;
        self.cut();
    }

    pub(super) fn of<'a>(
        &'a self,
        chain: u64,
        from: &'a [u8; 20],
    ) -> impl Iterator<Item = &'a Sent> + 'a {
        self.list.iter().filter(move |s| s.chain == chain && s.from == *from && s.signer.is_none())
    }

    /// The nonce the next transaction takes: the node's pending count, but
    /// never one this wallet already signed and sent, unless that one was
    /// not sent or dropped and its nonce is free again. None when there is none: one past
    /// u64::MAX would repeat a signed nonce if it saturated, and no
    /// transaction may carry u64::MAX itself (EIP-2681).
    pub fn next_nonce(&self, chain: u64, from: &[u8; 20], pending: u64) -> Option<u64> {
        self.of(chain, from)
            .filter(|s| !matches!(s.fate, Fate::Dropped | Fate::NotSent))
            .try_fold(pending, |most, s| Some(most.max(s.nonce.checked_add(1)?)))
            .and_then(usable)
    }
}

/// A nonce a transaction may carry, or None: none may carry u64::MAX
/// (EIP-2681), so a node that reports it is not believed.
pub fn usable(nonce: u64) -> Option<u64> {
    (nonce < u64::MAX).then_some(nonce)
}
