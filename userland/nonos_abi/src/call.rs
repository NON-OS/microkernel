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

use super::raw::raw_syscall;

#[inline]
pub fn syscall(num: i64, args: [u64; 6]) -> i64 {
    // SAFETY: entering the kernel touches no memory here; the kernel checks
    // every pointer argument against the mappings of this process, and each
    // wrapper calling this passes only buffers it holds for the call.
    unsafe { raw_syscall(num, args[0], args[1], args[2], args[3], args[4], args[5]) }
}
