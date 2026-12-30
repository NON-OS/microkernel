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

//! The names of the inboxes a capsule prints into (own_names.rs).

/// Whether `inbox` is one of the output inboxes a capsule owns: what it
/// printed, there for a parent to drain. Most have no parent that reads
/// them, so they fill once with the lines of the capsule and stay full; that
/// says nothing of whether the capsule reads its requests (process/stuck).
pub fn is_output(inbox: &str) -> bool {
    let pid = |rest: &str| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit());
    inbox.strip_prefix("stdout.").or_else(|| inbox.strip_prefix("stderr.")).is_some_and(pid)
}
