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

//! What a battery reading tells the kernel, apart from the calls that tell
//! it, so the rule can be held on a host: low said once each time it
//! starts, critical sent at every reading while it lasts and once more as
//! it ends, and the power-off run when it starts.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Levels {
    /// Tell the kernel the battery is low: it is, and has not been told.
    pub tell_low: bool,
    /// Run the wiped power-off: a battery has just become critical.
    pub power_off: bool,
    /// Send the critical word, with whether it holds; None while it is not
    /// critical and was not at the last word sent.
    pub send_critical: Option<bool>,
}

/// The rule for one reading: `low` and `critical` now, and what was told.
pub const fn levels(low: bool, low_told: bool, critical: bool, was_critical: bool) -> Levels {
    Levels {
        tell_low: low && !low_told,
        power_off: critical && !was_critical,
        send_critical: if critical || was_critical { Some(critical) } else { None },
    }
}
