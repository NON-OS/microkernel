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
//! Log time: milliseconds since the city opened its log, off the monotonic
//! clock, so a wall-clock correction never moves a record back. The log
//! header holds the wall-clock moment it opened.

use nonos_libc::{mk_time_millis, mk_uptime_ms};

pub struct Clock {
    opened_up_ms: i64,
}

impl Clock {
    pub fn start() -> (Clock, u64) {
        let wall = mk_time_millis().max(0) as u64;
        (Clock { opened_up_ms: mk_uptime_ms() }, wall)
    }

    pub fn now(&self) -> u64 {
        (mk_uptime_ms() - self.opened_up_ms).max(0) as u64
    }
}
