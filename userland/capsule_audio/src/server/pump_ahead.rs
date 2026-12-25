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

//! How much sound the driver holds, as the server counts it: the periods
//! written since its stream started, less the time it has played since, at
//! 48 kHz. A period short of the clients' sound is padded with silence and
//! goes out only when the driver is about to run out. Padded at once, the
//! first feeds of a play came out as a period of sound and two of silence
//! by turns for as long as the driver had room: on HD Audio, 230 ms of
//! gaps in the first third of a second, and the same at every move to
//! another driver.
//!
//! A driver that ran out played its own silence meanwhile, so the count
//! starts again from the next period written. Pure, so audio_proto_proofs
//! holds it.

/// A period, 1024 frames at 48 kHz, in microseconds.
pub const PERIOD_US: u64 = 1024 * 1_000_000 / 48_000;
/// A short period goes out once the driver holds less than this, a period:
/// the server steps every few milliseconds, well within one.
pub const PAD_BELOW_US: u64 = PERIOD_US;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Ahead {
    /// When the count starts, in milliseconds.
    from_ms: u64,
    /// Periods written since.
    periods: u64,
}

impl Ahead {
    /// The driver's stream started at `now_ms`, holding nothing.
    pub fn started(now_ms: u64) -> Self {
        Self { from_ms: now_ms, periods: 0 }
    }

    /// What the driver holds at `now_ms` by the count, in microseconds.
    pub fn held_us(&self, now_ms: u64) -> u64 {
        let played = now_ms.saturating_sub(self.from_ms).saturating_mul(1_000);
        self.periods.saturating_mul(PERIOD_US).saturating_sub(played)
    }

    /// A period went out at `now_ms`. One that finds the driver run out
    /// starts the count again.
    pub fn wrote(&mut self, now_ms: u64) {
        if self.held_us(now_ms) == 0 {
            *self = Self::started(now_ms);
        }
        self.periods += 1;
    }

    /// Whether a period short of the clients' sound may go out at `now_ms`.
    pub fn may_pad(&self, now_ms: u64) -> bool {
        self.held_us(now_ms) < PAD_BELOW_US
    }
}
