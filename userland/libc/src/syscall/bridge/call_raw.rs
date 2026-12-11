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

/// System call `num` with `args`, as the kernel reads them.
///
/// # Safety
///
/// Every argument the call `num` reads as an address must name memory this
/// process holds for the call: readable for as long as the call reads, and,
/// where the kernel writes, writable and not borrowed elsewhere meanwhile.
/// The kernel checks each address against the mappings of this process, so a
/// wrong one fails the call or reaches the memory of only this process; it
/// cannot see which of that memory Rust has lent out.
#[inline]
pub unsafe fn call_raw(num: i64, args: [u64; 6]) -> i64 {
    // SAFETY: `raw` asks what this function asks, which its caller holds.
    unsafe { raw(num, args[0], args[1], args[2], args[3], args[4], args[5]) }
}

/// `call_raw` under the name capsules call it by, safe until each of them
/// calls it in an unsafe block of its own; it then becomes unsafe too
/// (docs/security/holes.md, H-57).
#[inline]
pub fn mk_syscall_raw(num: i64, args: [u64; 6]) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(num, args) }
}
