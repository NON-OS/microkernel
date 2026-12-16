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

//! The ABI of MkCpuTime: the selector in its first argument and the answer
//! it gives. Pure, so kernel_proofs holds it.

/// The CPU time of the calling thread alone.
pub(crate) const CPU_TIME_THREAD: u64 = 0;
/// The CPU time of the whole process of the calling thread.
pub(crate) const CPU_TIME_PROCESS: u64 = 1;

/// Whether `selector` asks for the whole thread group; None for any other
/// value, which the call refuses EINVAL rather than read as one of these.
pub(crate) fn whole_group(selector: u64) -> Option<bool> {
    match selector {
        CPU_TIME_THREAD => Some(false),
        CPU_TIME_PROCESS => Some(true),
        _ => None,
    }
}

/// Nanoseconds as the call returns them: past i64::MAX, which no machine
/// runs for (292 years), it stays there instead of reading as an errno.
pub(crate) fn answer(ns: u64) -> i64 {
    i64::try_from(ns).unwrap_or(i64::MAX)
}
