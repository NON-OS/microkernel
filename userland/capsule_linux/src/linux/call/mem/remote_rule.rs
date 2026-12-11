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
//! What process_madvise refuses once its array is read, in the Linux order:
//! a pidfd whose process is gone, then advice past the four Linux gives
//! another process (WILLNEED, COLD, PAGEOUT, COLLAPSE), then any process
//! but the caller, which needs CAP_SYS_NICE no guest holds. Pure, so the
//! host proofs hold it.

pub const REMOTE_ADVICE: [u64; 4] = [3, 20, 21, 25];

#[derive(Debug, PartialEq, Eq)]
pub enum Bar {
    Gone,
    Invalid,
    Privilege,
}

/// `target` is the pid the pidfd keeps, 0 once its process is gone; `me`
/// the caller.
pub fn bar(advice: u64, target: u32, me: u32) -> Option<Bar> {
    match () {
        _ if target == 0 => Some(Bar::Gone),
        _ if !REMOTE_ADVICE.contains(&advice) => Some(Bar::Invalid),
        _ if target != me => Some(Bar::Privilege),
        _ => None,
    }
}
