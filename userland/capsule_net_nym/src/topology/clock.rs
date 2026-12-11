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

//! `now_ms`: wall-clock milliseconds, or `TopologyError::Clock` if the clock is unset.

use nonos_libc::mk_time_millis;

use super::types::TopologyError;

pub fn now_ms() -> Result<u64, TopologyError> {
    let now = mk_time_millis();
    if now < 0 {
        return Err(TopologyError::Clock);
    }
    Ok(now as u64)
}
