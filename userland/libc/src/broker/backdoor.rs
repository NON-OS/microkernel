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

use crate::syscall::{call_raw, N_MK_HV_BACKDOOR};

/// One VMware backdoor call: the absolute pointer commands and the
/// version, on a host that answers them. `out` gets EAX, EBX, ECX and EDX.
#[no_mangle]
pub extern "C" fn mk_hv_backdoor(cmd: u32, arg: u32, out: *mut [u32; 4]) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_HV_BACKDOOR, [cmd as u64, arg as u64, out as u64, 0, 0, 0]) }
}
