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

//! The time left given only once the battery's rate has held steady: a
//! rate read just after the charger came out, or while the load moves,
//! gives a time that swings by hours from one minute to the next. The rate
//! of the one battery moving is held to its first reading; one that strays
//! from it by more than WITHIN percent, turns, or is no longer given starts
//! the wait again, and the time is given once it held for STEADY_MS. Until
//! then the word says the time is being worked out (`CALCULATING`). Pure:
//! nonos_aml_proofs holds it.

use super::word::{CALCULATING, MINUTES_KNOWN, MINUTES_MAX, MINUTES_SHIFT};

/// How long the rate must hold before the time is given.
pub const STEADY_MS: u64 = 120_000;
/// How far from its first reading the rate may stray and still hold, in
/// percent of it. Our bound, from no source: firmware's rate moves by a few
/// percent between readings at a steady load.
pub const WITHIN: u64 = 10;

/// A battery's way and rate: charging, and mA or mW as its _BST gives it.
pub type Rate = (bool, u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steady {
    /// The rate held to, and since when.
    from: Option<(Rate, u64)>,
    /// Whether it held for STEADY_MS at the last reading.
    pub held: bool,
}

impl Steady {
    /// A reading at `now` of the one battery moving, None when no single
    /// battery moves or its firmware gives no rate.
    pub fn seen(&mut self, rate: Option<Rate>, now: u64) {
        self.from = match (self.from, rate) {
            (_, None) => None,
            (Some((was, since)), Some(r)) if holds(was, r) => Some((was, since)),
            (_, Some(r)) => Some((r, now)),
        };
        self.held = self.from.is_some_and(|(_, since)| now.saturating_sub(since) >= STEADY_MS);
    }
}

/// Whether `r` is still the rate `was`: the same way, and within WITHIN
/// percent of it.
fn holds(was: Rate, r: Rate) -> bool {
    was.0 == r.0 && u64::from(was.1.abs_diff(r.1)) * 100 <= u64::from(was.1) * WITHIN
}

/// The word `w` with its time left kept back until the rate `held`: the
/// minutes become CALCULATING. A word with no time left is left as it is.
pub fn hold(w: u64, held: bool) -> u64 {
    if held || w & MINUTES_KNOWN == 0 {
        return w;
    }
    let minutes = u64::from(MINUTES_MAX) << MINUTES_SHIFT;
    (w & !(MINUTES_KNOWN | minutes)) | CALCULATING
}
