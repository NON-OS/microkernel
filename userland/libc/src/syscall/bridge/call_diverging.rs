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
use crate::syscall::raw::raw;

#[inline]
pub(crate) fn call_diverging(num: i64, args: [u64; 6]) -> ! {
    // SAFETY: as `call_raw`: the kernel checks every pointer argument, and the
    // callers pass none (exit-like calls that do not come back).
    let _ = unsafe { raw(num, args[0], args[1], args[2], args[3], args[4], args[5]) };
    loop {
        core::hint::spin_loop();
    }
}
