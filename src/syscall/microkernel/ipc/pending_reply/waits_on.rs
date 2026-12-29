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

//! The server a caller waits on, for the stuck line of a development kernel
//! (process/stuck): the one whose queue holds a call of the caller it has
//! not given up. Only tried: it runs from the timer of the boot CPU.

use super::state::PENDING;

pub(crate) fn server_of(caller: u32) -> Option<u32> {
    let queues = PENDING.try_lock()?;
    let owed = |q: &super::queue::Queue| q.calls.iter().any(|e| e.pid == caller && !e.given_up);
    queues.iter().find(|(_, q)| owed(q)).map(|(&server, _)| server)
}
