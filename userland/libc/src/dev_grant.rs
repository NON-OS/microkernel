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

//! `nonos dev grant` (MkDevGrant): ask that an app built on this machine be
//! granted one capability, which the kernel grants only when the code it
//! writes to the console is typed back.

use crate::syscall::{call_raw, N_MK_DEV_GRANT};

/// The length of the tag of this machine on a build (the kernel local trailer).
pub const DEV_TAG_LEN: usize = 72;

/// Ask for `unit`, one capability as a manifest phrase names it, for the app
/// `elf` is, tagged here for `ceiling` by `tag`. 0 when the code is on the
/// console; EPERM for a tag that is not this machine on these bytes and
/// this ceiling, EINVAL for a unit not listed or not in the ceiling, EBUSY
/// while another request waits or while the wait after a wrong code runs
/// (1 s, doubling to an hour), EACCES once the requests of this boot not
/// confirmed are spent.
pub fn mk_dev_grant_request(elf: &[u8], tag: &[u8; DEV_TAG_LEN], ceiling: u64, unit: u64) -> i64 {
    let args = [0, elf.as_ptr() as u64, elf.len() as u64, tag.as_ptr() as u64, ceiling, unit];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DEV_GRANT, args) }
}

/// Grant what waits, with the code the console showed: the grants of the app, or
/// EACCES for a code that is not the one shown.
pub fn mk_dev_grant_confirm(code: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DEV_GRANT, [1, u64::from(code), 0, 0, 0, 0]) }
}

/// What the app `elf` is has been granted.
pub fn mk_dev_grant_query(elf: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DEV_GRANT, [2, elf.as_ptr() as u64, elf.len() as u64, 0, 0, 0]) }
}
