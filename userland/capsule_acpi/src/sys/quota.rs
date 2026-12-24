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

//! How often an event's line is said. Firmware can raise an event as fast as
//! the storm bounds let it, and one line each would flood the log a person
//! reads: one line per kind of line and source a minute, then, when the next
//! is said, how many like it were held. A source seen for the first time is
//! said at once. The keys kept are bounded: past `KEYS`, every new source of
//! a kind shares one key, so a firmware that names new sources without end
//! still says one line a minute. Pure: capsule_acpi_proofs holds it.

use alloc::collections::BTreeMap;

/// The least time between two lines of one kind and source.
pub const QUIET_MS: u64 = 60_000;
/// Sources kept apart; more than any machine raises events from.
pub const KEYS: usize = 256;
/// The key the sources past KEYS share.
const SHARED: u64 = u64::MAX;

/// The kinds of line the quota holds back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    NotifyUnserved,
    EcNoMethod,
    EcFaulted,
    GpeCut,
    GpeArmed,
    /// The EC had more events than one pass reads (`ec::serve`).
    EcBehind,
    /// The event registers could not be reached during an SCI.
    SciUnreachable,
    /// A driver asked for a part this release leaves off (`release`).
    OffInRelease,
}

#[derive(Debug, Default)]
pub struct Quota {
    /// Per kind and source: when its last line was said, and the lines
    /// held since.
    seen: BTreeMap<(Kind, u64), (u64, u64)>,
}

impl Quota {
    /// Whether to say a line of `kind` from `source` at `now_ms`: Some with
    /// the lines held since the last one, None to hold this one too.
    pub fn say(&mut self, kind: Kind, source: u64, now_ms: u64) -> Option<u64> {
        let key = if self.seen.contains_key(&(kind, source)) || self.seen.len() < KEYS {
            (kind, source)
        } else {
            (kind, SHARED)
        };
        match self.seen.get_mut(&key) {
            None => {
                self.seen.insert(key, (now_ms, 0));
                Some(0)
            }
            Some((last, held)) => {
                if now_ms.saturating_sub(*last) >= QUIET_MS || now_ms < *last {
                    let h = *held;
                    (*last, *held) = (now_ms, 0);
                    Some(h)
                } else {
                    *held = held.saturating_add(1);
                    None
                }
            }
        }
    }
}
