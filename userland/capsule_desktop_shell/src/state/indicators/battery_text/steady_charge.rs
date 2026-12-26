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
//! A charge that leaps further than any battery moves in the time since the
//! last one believed, as a firmware's bad answer or a counter that wrapped
//! gives: held back, and the bar says the reading is not available, until
//! the same charge has held for `CONFIRM_MS`, as a battery swapped or a
//! gauge that recalibrated does. Pure, so the host proofs pin it.

/// How far the charge may move between two reads close together.
pub const JUMP: u32 = 15;
/// And one point more for each this long between them: no battery drains
/// a point in less.
pub const MS_PER_POINT: u64 = 30_000;
/// How long a charge that leapt must hold before it is believed.
pub const CONFIRM_MS: u64 = 5_000;
/// Two reads this close are the same charge.
const SAME: u32 = 2;

/// A charge, and when it was read in milliseconds.
type Reading = (u32, u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steady {
    believed: Option<Reading>,
    held: Option<Reading>,
}

impl Steady {
    /// Whether charge `p`, read at `now` in milliseconds, is believed.
    pub fn take(&mut self, p: u32, now: u64) -> bool {
        let Some((b, at)) = self.believed else { return self.believe(p, now) };
        let room = JUMP.saturating_add(
            u32::try_from(now.saturating_sub(at) / MS_PER_POINT).unwrap_or(u32::MAX),
        );
        if p.abs_diff(b) <= room {
            return self.believe(p, now);
        }
        match self.held {
            Some((q, since)) if p.abs_diff(q) <= SAME => {
                now.saturating_sub(since) >= CONFIRM_MS && self.believe(p, now)
            }
            _ => {
                self.held = Some((p, now));
                false
            }
        }
    }

    /// The state from what was kept, and back.
    pub fn from_parts(believed: Option<Reading>, held: Option<Reading>) -> Self {
        Steady { believed, held }
    }

    pub fn parts(self) -> (Option<Reading>, Option<Reading>) {
        (self.believed, self.held)
    }

    fn believe(&mut self, p: u32, now: u64) -> bool {
        (self.believed, self.held) = (Some((p, now)), None);
        true
    }
}
