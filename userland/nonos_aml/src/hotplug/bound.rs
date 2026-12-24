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

//! A whole check's time. Each `_STA` a check asks is held to the
//! evaluation's own budget, but a bus check asks one for every device below
//! the notified one (up to `targets`' bound), so firmware whose `_STA` runs
//! long on each would hold the service on one check for many seconds. The
//! check stops once `CHECK_LIMIT_MS` has passed since it began; the devices
//! not yet looked at are left as they were, neither probed nor let go.

/// How long one check may take before the devices left are left as they are.
pub const CHECK_LIMIT_MS: u64 = 2000;

/// How a check ended: `looked` of the `of` devices it covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Looked {
    pub looked: usize,
    pub of: usize,
    /// Milliseconds from its start to its last look, or to the stop.
    pub ms: u64,
}

impl Looked {
    /// Whether the time ran out with devices still to look at.
    pub fn cut(&self) -> bool {
        self.looked < self.of
    }
}

/// `look` at each of `targets` in order, while `clock` (milliseconds) says
/// less than `CHECK_LIMIT_MS` has passed since the first. The first, the
/// device firmware notified, is always looked at.
pub fn bounded<T: Copy>(
    targets: &[T],
    clock: &mut dyn FnMut() -> u64,
    look: &mut dyn FnMut(T),
) -> Looked {
    let start = clock();
    let mut ms = 0;
    for (i, t) in targets.iter().enumerate() {
        ms = clock().saturating_sub(start);
        if i > 0 && ms >= CHECK_LIMIT_MS {
            return Looked { looked: i, of: targets.len(), ms };
        }
        look(*t);
    }
    Looked { looked: targets.len(), of: targets.len(), ms }
}
