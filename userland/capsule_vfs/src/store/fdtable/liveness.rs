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

//! What the sweep of a full link pool asks the kernel: the uptime and
//! whether a maker lives. Apart from the store, as time.rs is, so a host
//! proof that mounts the store answers both itself.

pub(super) fn uptime_ms() -> i64 {
    nonos_libc::mk_uptime_ms()
}

pub(super) fn pid_alive(pid: u32) -> bool {
    nonos_libc::mk_pid_alive(pid)
}
