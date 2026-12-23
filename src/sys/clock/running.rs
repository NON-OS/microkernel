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

//! The date of a machine whose hardware clock the kernel cannot read.

/// The date the running clock gives, in seconds. None while the clock was
/// never anchored to a real time, or reads before its anchor: uptime is no
/// date.
pub(super) fn running_seconds(boot_unix_ms: u64, now_unix_ms: u64) -> Option<u64> {
    (boot_unix_ms != 0 && now_unix_ms >= boot_unix_ms).then_some(now_unix_ms / 1000)
}
