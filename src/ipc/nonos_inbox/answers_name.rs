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

//! Where the answers to a capsule's own calls arrive (MkIpcCall), apart
//! from the reply inbox it was spawned with: that one the kernel empties
//! while it waits on the capsule for a round trip of its own, so an answer
//! to the capsule landing there would be read by the kernel.

extern crate alloc;

use alloc::format;
use alloc::string::String;

/// Messages it holds: the answers of the call waiting now and of calls
/// that gave up, eight at most from one server (pending_reply/share.rs).
/// Each call reads it empty, so they never gather past a few servers.
pub const ANSWERS_CAPACITY: usize = 64;

/// The inbox the calls of the capsule `pid` are answered in.
pub fn answers(pid: u32) -> String {
    format!("answers.{}", pid)
}

/// Whether `inbox` is one of these: a late answer in it waits for the next
/// call, so its age says nothing of whether the capsule reads its requests.
#[cfg(any(test, feature = "nonos-dev-attest"))]
pub fn is_answers(inbox: &str) -> bool {
    inbox.starts_with("answers.")
}
