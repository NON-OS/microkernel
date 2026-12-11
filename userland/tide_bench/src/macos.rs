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

//! What macOS says an Apple core has, for the comparison runs on Apple
//! silicon: whether SME and its int8 outer products are there
//! (`hw.optional.arm.FEAT_SME`, `hw.optional.arm.SME_I8I32`), and the
//! the L2 of performance cluster (`hw.perflevel0.l2cachesize`). macOS saves a
//! the streaming state of the process across switches, as Linux does.

use std::ffi::{c_char, c_int, c_void, CStr};

extern "C" {
    fn sysctlbyname(
        name: *const c_char,
        old: *mut c_void,
        old_len: *mut usize,
        new: *const c_void,
        new_len: usize,
    ) -> c_int;
}

/// A numeric sysctl, 4 or 8 bytes as the kernel gives it; None where the
/// name is unknown to this macOS.
fn number(name: &CStr) -> Option<u64> {
    let mut value = [0u8; 8];
    let mut len = value.len();
    // SAFETY: the name is NUL-terminated; `value` is writable for `len`
    // bytes, and the call writes at most `len` and says how many.
    let rc = unsafe {
        sysctlbyname(name.as_ptr(), value.as_mut_ptr().cast(), &mut len, core::ptr::null(), 0)
    };
    match (rc, len) {
        (0, 4) => Some(u32::from_le_bytes(value[..4].try_into().ok()?).into()),
        (0, 8) => Some(u64::from_le_bytes(value)),
        _ => None,
    }
}

/// SME with its int8 products, as the SME class needs.
pub(crate) fn sme() -> bool {
    number(c"hw.optional.arm.FEAT_SME") == Some(1)
        && number(c"hw.optional.arm.SME_I8I32") == Some(1)
}

/// The performance cores' L2, in bytes.
pub(crate) fn l2() -> Option<usize> {
    number(c"hw.perflevel0.l2cachesize").and_then(|n| usize::try_from(n).ok())
}
