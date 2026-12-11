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

//! The memory protection key calls. A guest is given no protection keys:
//! key 0, the default every page carries, is the only one, as on a machine
//! whose processor has none. So pkey_alloc answers ENOSPC, pkey_free has no
//! key a guest could hold to free, and pkey_mprotect with key -1 is
//! mprotect. Pure, so the host proofs hold every answer.

use crate::linux::abi::errno;

/// PKEY_DISABLE_ACCESS | PKEY_DISABLE_WRITE: the rights a new key may start
/// with.
const RIGHTS: u64 = 0x3;
/// The key that means none, in pkey_mprotect.
const NO_KEY: i32 = -1;

/// `pkey_alloc(flags, access_rights)`: EINVAL for flags or unknown rights,
/// as Linux checks them first, then ENOSPC, since no key is free.
pub fn pkey_alloc(flags: u64, rights: u64) -> u64 {
    match flags != 0 || rights & !RIGHTS != 0 {
        true => errno::fail(errno::EINVAL),
        false => errno::fail(errno::ENOSPC),
    }
}

/// `pkey_free(pkey)`: no key was ever handed out, so every one is EINVAL.
pub fn pkey_free(_pkey: u64) -> u64 {
    errno::fail(errno::EINVAL)
}

/// The refusal of `pkey_mprotect(addr, len, prot, pkey)`: None for key -1, which
/// is plain mprotect; EINVAL for any key, none being allocated.
pub fn pkey_refusal(pkey: u64) -> Option<u64> {
    match pkey as u32 as i32 {
        NO_KEY => None,
        _ => Some(errno::fail(errno::EINVAL)),
    }
}
