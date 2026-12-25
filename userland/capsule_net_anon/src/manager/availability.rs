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

//! Where Tor stands for a caller asking now, from what the manager holds.

pub use super::availability_rule::{judge, Availability, Facts, Why};

/// The facts as the manager holds them now.
pub fn facts(state: &super::Manager, now: u64) -> Facts {
    Facts {
        began: state.began,
        now,
        directory: state.bootstrap == super::Bootstrap::Ready || state.refreshing,
        valid_until: state.valid_until,
        link_up: state.link.is_some(),
        link_wanted_since: state.link_wanted_since,
        last: state.last,
        outdated: state.outdated,
        down_since: state.down_since,
    }
}

/// Where Tor stands for a caller asking now.
pub fn of(state: &super::Manager, now: u64) -> Availability {
    judge(&facts(state, now))
}
