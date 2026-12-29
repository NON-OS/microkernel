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
//! What the audio service said when the Sound page asked whether this
//! Whether the clock can judge a certificate, as the Network page says it.
//! Tor, Nym and secure sites are each checked against the clock, and each
//! refuses a clock that was never set or reads before this release was
//! made; the page says so, and what to do, so a refused site is not a
//! mystery.

use crate::settings::schema::rows::Tone;

/// 2026-01-01 as `YYYYMMDDhhmmss`: the floor net.nym, net.anon and the
/// browser hold a clock to.
pub const FLOOR: u64 = 20260101000000;

/// What to do, under the row's label, while the clock is not right.
pub const SET_CLOCK: &str = "Set the clock to use Tor, Nym and secure sites";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clock {
    /// Not read yet: the Network page has not been opened.
    Unasked,
    /// The clock was never set, or could not be read.
    Unset,
    /// It reads a time before this release was made.
    Wrong,
    /// It can judge a certificate.
    Right,
}

/// The clock that reads `now`, as `YYYYMMDDhhmmss` (zero when unread).
pub fn judge(now: u64) -> Clock {
    match now {
        0 => Clock::Unset,
        n if n < FLOOR => Clock::Wrong,
        _ => Clock::Right,
    }
}

/// The line under the label while the clock can judge a certificate.
pub const CHECKED: &str = "Secure sites are checked against it.";
/// The line under the label while the clock is right and the default
/// network is Tor or Nym: net.ntp asks a time server on Direct alone, so on
/// those routes the time is the machine clock and was never fetched.
pub const NOT_FETCHED: &str = "Time is not fetched over Tor or Nym";
/// The line before the page has read the clock.
pub const UNREAD: &str = "Read each time this page opens";

/// The row's value, its tone, and the line under its label: always one, so
/// the row's height holds whatever the clock reads.
pub fn said(c: Clock) -> (&'static str, Tone, &'static str) {
    match c {
        Clock::Unasked => ("--", Tone::Idle, UNREAD),
        Clock::Unset => ("Not set", Tone::Warn, SET_CLOCK),
        Clock::Wrong => ("Wrong", Tone::Warn, SET_CLOCK),
        Clock::Right => ("Set", Tone::Ok, CHECKED),
    }
}

/// The line under the label, with the default network: on a route that is
/// not Direct a right clock says the time was not fetched.
pub fn note(c: Clock, direct: bool) -> &'static str {
    match (c, direct) {
        (Clock::Right, false) => NOT_FETCHED,
        _ => said(c).2,
    }
}
