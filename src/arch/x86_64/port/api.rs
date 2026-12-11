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

//! The port handle constructor `port` for any `PortValue` width, and
//! `get_stats` for the port I/O counters.

use super::stats::{PortStats, PORT_STATS};
use super::types::{Port, PortValue};

#[inline]
pub const fn port<T: PortValue>(port: u16) -> Port<T> {
    Port::new(port)
}

pub fn get_stats() -> &'static PortStats {
    &PORT_STATS
}
