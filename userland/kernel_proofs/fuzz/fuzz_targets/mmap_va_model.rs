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

//! The model mmap_va_views holds the allocator of the kernel to: the ranges
//! handed out, and what a release of each must do.

pub const PAGE: u64 = 4096;

#[derive(Clone, Copy, Debug)]
pub struct Live {
    pub base: u64,
    pub pages: u64,
    pub guarded: bool,
}

impl Live {
    /// The addresses it takes, its guard pages included.
    pub fn span(&self) -> (u64, u64) {
        let g = u64::from(self.guarded);
        (self.base - g * PAGE, self.base + (self.pages + g) * PAGE)
    }
}

pub fn disjoint(live: &[Live]) -> bool {
    let mut spans: Vec<(u64, u64)> = live.iter().map(Live::span).collect();
    spans.sort_unstable();
    spans.windows(2).all(|w| w[0].1 <= w[1].0)
}

/// Whether a plain `release(base, pages)` should succeed: an exact live
/// range, or every page of the stretch inside live plain ranges.
pub fn plain_ok(live: &[Live], base: u64, pages: u64) -> bool {
    if pages == 0 {
        return false;
    }
    if live.iter().any(|l| l.base == base && l.pages == pages) {
        return true;
    }
    let end = base + pages * PAGE;
    base % PAGE == 0
        && (base..end).step_by(PAGE as usize).all(|p| {
            live.iter().any(|l| !l.guarded && l.base <= p && p < l.base + l.pages * PAGE)
        })
}

/// The model after a successful plain release: an exact range goes whole,
/// plain ranges keep what lies outside the stretch.
pub fn take(live: &mut Vec<Live>, base: u64, pages: u64) {
    if let Some(i) = live.iter().position(|l| l.base == base && l.pages == pages) {
        live.remove(i);
        return;
    }
    let end = base + pages * PAGE;
    let mut out = Vec::new();
    for l in live.drain(..) {
        let l_end = l.base + l.pages * PAGE;
        if l.guarded || l_end <= base || end <= l.base {
            out.push(l);
            continue;
        }
        if l.base < base {
            out.push(Live { base: l.base, pages: (base - l.base) / PAGE, guarded: false });
        }
        if end < l_end {
            out.push(Live { base: end, pages: (l_end - end) / PAGE, guarded: false });
        }
    }
    *live = out;
}
