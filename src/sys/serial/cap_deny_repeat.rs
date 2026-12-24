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

//! A `[CAP-DENY]` line said once a boot, pure: the first time a process is
//! refused a peer the line is echoed, its repeats are counted, and the count
//! is said again at each power of ten (10, 100, ...), so a refusal met in a
//! loop leaves one line and a few counts in place of one line per attempt.
//! The whole line is kept, not a hash of it, so no name a caller chooses can
//! pass for another line and quiet it. Past KEPT lines a new one is echoed
//! each time, under the per-second budget alone. Held in kernel_proofs
//! (cap_deny_repeat_tests).

use super::cap_deny_line::MAX;

/// The lines remembered in one boot.
pub(crate) const KEPT: usize = 32;

/// What becomes of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// Echo it: the first of its kind, or one past what is kept.
    First,
    /// Echo it with this count: the repeats reached a power of ten.
    Again(u32),
    /// Count it and say nothing.
    Quiet,
}

#[derive(Clone, Copy)]
struct Seen {
    line: [u8; MAX],
    len: usize,
    count: u32,
}

/// The lines met this boot and how often each came.
pub(crate) struct Repeats {
    seen: [Seen; KEPT],
    used: usize,
}

impl Repeats {
    pub(crate) const fn new() -> Self {
        Repeats { seen: [Seen { line: [0; MAX], len: 0, count: 0 }; KEPT], used: 0 }
    }

    /// What becomes of the cleaned line `line`, at most MAX bytes.
    pub(crate) fn note(&mut self, line: &[u8]) -> Said {
        let line = &line[..line.len().min(MAX)];
        let kept = &mut self.seen[..self.used];
        if let Some(s) = kept.iter_mut().find(|s| &s.line[..s.len] == line) {
            s.count = s.count.saturating_add(1);
            return if power_of_ten(s.count) { Said::Again(s.count) } else { Said::Quiet };
        }
        if let Some(s) = self.seen.get_mut(self.used) {
            s.line[..line.len()].copy_from_slice(line);
            s.len = line.len();
            s.count = 1;
            self.used += 1;
        }
        Said::First
    }
}

/// Whether `n` is a power of ten. A repeat's count is 2 at least, so the
/// first said is 10.
fn power_of_ten(n: u32) -> bool {
    let mut m = n;
    while m >= 10 && m % 10 == 0 {
        m /= 10;
    }
    m == 1
}
