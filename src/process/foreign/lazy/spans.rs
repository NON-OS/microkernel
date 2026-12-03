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

//! A guest's lazy spans: sorted, disjoint `[at, end)` with their peer
//! protection, pure.

use alloc::vec::Vec;

/// At most this many spans an address space; past it a span is backed at once.
pub(super) const MOST: usize = 8192;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub(super) struct Spans {
    v: Vec<(u64, u64, u64)>,
}

impl Spans {
    /// `[at, end)` with `prot`, over whatever was there; false when full.
    pub(super) fn add(&mut self, at: u64, end: u64, prot: u64) -> bool {
        self.cut(at, end, None);
        if at >= end || self.v.len() >= MOST {
            return false;
        }
        let i = self.v.partition_point(|s| s.0 < at);
        self.v.insert(i, (at, end, prot));
        /* One span where two meet with one protection: a mapping comes in pieces. */
        if i + 1 < self.v.len() && self.v[i + 1].0 == end && self.v[i + 1].2 == prot {
            self.v[i].1 = self.v.remove(i + 1).1;
        }
        if i > 0 && self.v[i - 1].1 == at && self.v[i - 1].2 == prot {
            self.v[i - 1].1 = self.v.remove(i).1;
        }
        true
    }

    /// `[at, end)` dropped, or given `prot` where a span covers it.
    pub(super) fn cut(&mut self, at: u64, end: u64, prot: Option<u64>) {
        if !self.v.iter().any(|&(s, e, _)| s < end && e > at) {
            return;
        }
        let mut out = Vec::with_capacity(self.v.len() + 2);
        for &(s, e, p) in &self.v {
            if e <= at || s >= end {
                out.push((s, e, p));
                continue;
            }
            out.extend((s < at).then_some((s, at, p)));
            out.extend(prot.map(|q| (s.max(at), e.min(end), q)));
            out.extend((e > end).then_some((end, e, p)));
        }
        self.v = out;
    }

    /// The protection of the span covering `va`.
    pub(super) fn covers(&self, va: u64) -> Option<u64> {
        let i = self.v.partition_point(|s| s.1 <= va);
        self.v.get(i).filter(|s| s.0 <= va).map(|s| s.2)
    }
}
