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

//! When the thermal word goes to the kernel, is said on the console, and
//! powers the machine off, apart from the calls that do each, so the rule
//! can be held on a host.

use crate::sys::thermal_word::{CRITICAL, HOT, PASSIVE};

/// How long the kernel goes without a word before it is sent again.
pub const RESEND_MS: u64 = 60_000;
const FLAGS: u64 = PASSIVE | HOT | CRITICAL;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Report {
    /// Send the word: it changed, a minute passed, or a zone is critical.
    pub send: bool,
    /// Say it on the console: the trip points reached changed.
    pub say: bool,
    /// Power off: a zone has just become critical.
    pub power_off: bool,
}

/// What to do with word `w` at `now`, given the word last sent and when.
pub fn report(last: Option<u64>, last_ms: u64, now: u64, w: u64) -> Report {
    let due = now.saturating_sub(last_ms) >= RESEND_MS;
    let critical = w & CRITICAL != 0;
    if last == Some(w) && !due && !critical {
        return Report { send: false, say: false, power_off: false };
    }
    Report {
        send: true,
        say: last.map(|r| r & FLAGS) != Some(w & FLAGS),
        power_off: critical && last.is_none_or(|r| r & CRITICAL == 0),
    }
}
