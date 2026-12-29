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

//! The kernel log line the Terminal leaves as the job in front ends and the
//! prompt takes the keys again, so a booted run shows whether a typed line
//! came before or after it. The line never carries what was typed, which
//! could be anything; only the status and how long the job ran.

use alloc::format;
use alloc::vec::Vec;

/// `[TERM-JOB] the job in front ended with status <s> after <ms> ms`.
pub fn front_ended(status: i32, ms: u32) -> Vec<u8> {
    format!("[TERM-JOB] the job in front ended with status {status} after {ms} ms\n").into_bytes()
}
