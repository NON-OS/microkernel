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

//! Which entry of a claim's requester ids lets a message through (spec
//! 48882, 2.2.2), pure: the rule intr_stopped.rs asks of the live table.

use super::intr_rule::passes_any;

/// SysMgt (entry bits 105:104) and IoCtl (100:99), in the second quadword:
/// 00b, so a system management or port I/O message is target aborted.
const SYS_MGT: u64 = 0b11 << 40;
const IO_CTL: u64 = 0b11 << 35;

/// Whether an entry, by its second and third quadwords `q1` and `q2`, stops
/// every message the device writes though it names no table: IV with IntCtl
/// abort and nothing passed, and no system management or port I/O message
/// let through.
pub const fn stops_all(q1: u64, q2: u64) -> bool {
    !passes_any(q2) && q2 & (0b11 << 60) == 0 && q1 & (SYS_MGT | IO_CTL) == 0
}

/// Of the requester ids a claim carries, the first whose entry, as `entry`
/// reads its second and third quadwords, does not stop every message, and
/// whether it could be read at all; None when each one does. No id at all
/// is no proof, and is refused as an unread one.
pub fn first_open(ids: &[u16], entry: impl Fn(u16) -> Option<(u64, u64)>) -> Option<(u16, bool)> {
    if ids.is_empty() {
        return Some((0, false));
    }
    ids.iter().find_map(|&id| match entry(id) {
        Some((q1, q2)) if stops_all(q1, q2) => None,
        Some(_) => Some((id, true)),
        None => Some((id, false)),
    })
}
