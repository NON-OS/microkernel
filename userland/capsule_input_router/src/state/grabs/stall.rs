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

//! A holder that did not take one event of its grabbed stream. Its inbox
//! may be full for a moment while it draws; it keeps the grab, and the
//! events that follow reach it. A holder that is dead, or that has taken
//! none for STALL_MS, lets go: the lost event may be the release edge that
//! would have ended the grab, and a grab that outlives its holder's
//! attention swallows all input.

use super::GrabTable;

/// How long a living holder may go without taking an event before its grab
/// is let go.
pub const STALL_MS: i64 = 2_000;

impl GrabTable {
    /// The holder `pid` did not take an event at `now_ms`; whether its grab
    /// is to be let go.
    pub fn unanswered(&mut self, pid: u32, now_ms: i64) -> bool {
        if !nonos_libc::mk_pid_alive(pid) {
            return true;
        }
        let since = match self.stalled {
            Some((held, since)) if held == pid => since,
            _ => {
                self.stalled = Some((pid, now_ms));
                now_ms
            }
        };
        now_ms.saturating_sub(since) >= STALL_MS
    }

    /// The holder `pid` took an event: any run of missed ones is over.
    pub fn answered(&mut self, pid: u32) {
        if self.stalled.is_some_and(|(held, _)| held == pid) {
            self.stalled = None;
        }
    }
}
