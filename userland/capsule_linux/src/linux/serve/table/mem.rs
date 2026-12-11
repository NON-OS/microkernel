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

//! Calls that shape the address space of the guest.

use crate::linux::abi::errno;
use crate::linux::abi::nr;
use crate::linux::call;
use crate::linux::guest::Guest;

pub fn mem_ops(guest: &mut Guest, nr: u64, a: [u64; 6]) -> Option<u64> {
    Some(match nr {
        nr::BRK => call::brk(guest, a[0]),
        nr::MMAP => call::mmap(guest, call::MapReq::from_args(a)),
        nr::MUNMAP => call::munmap(guest, a[0], a[1]),
        nr::MPROTECT => call::mprotect(guest, a[0], a[1], a[2]),
        nr::MREMAP => call::mremap(guest, a[0], a[1], a[2], a[3]),
        nr::MSYNC => call::mem::msync(guest, a[0], a[1], a[2]),
        nr::MINCORE => call::mem::mincore(guest, a[0], a[1], a[2]),
        nr::MLOCK | nr::MUNLOCK => call::mem::mlock(guest, a[0], a[1]),
        nr::MLOCK2 => call::mem::mlock2(guest, a[0], a[1], a[2]),
        nr::MLOCKALL => call::mem::mlockall(a[0]),
        nr::MUNLOCKALL => errno::ok(0),
        nr::MADVISE => call::mem::madvise(guest, a[0], a[1], a[2]),
        nr::PROCESS_MADVISE => call::mem::process_madvise(guest, a),
        nr::GET_MEMPOLICY => call::mem::get_mempolicy(guest, a[0], a[1], a[2], a[4]),
        nr::SET_MEMPOLICY | nr::MBIND => call::mem::set_mempolicy(),
        nr::SET_MEMPOLICY_HOME_NODE => call::mem::set_mempolicy_home_node(a[0], a[1], a[2], a[3]),
        nr::MIGRATE_PAGES => {
            call::mem::migrate_pages(guest, guest.pid as u64, [a[0], a[1], a[2], a[3]])
        }
        nr::MOVE_PAGES => call::mem::move_pages(guest, &guest.regions, guest.pid as u64, a),
        nr::PKEY_ALLOC => call::mem::pkey_alloc(a[0], a[1]),
        nr::PKEY_FREE => call::mem::pkey_free(a[0]),
        nr::PKEY_MPROTECT => {
            call::mem::pkey_refusal(a[3]).unwrap_or_else(|| call::mprotect(guest, a[0], a[1], a[2]))
        }
        _ => return None,
    })
}
