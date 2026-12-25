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

//! The table of the capability core calls: each names slots in the calling
//! the capability table of the process by handle. A capability reaches another
//! process only by IPC transfer. Every call returns 0, or a negative errno:
//! EBADF for a handle out of range, ENOENT for an empty slot, EBUSY for an
//! occupied destination, EPERM for rights that would grow, a badge set
//! twice, a kind that cannot be minted or a class the table refuses.

use crate::syscall::{
    call_raw, N_OBJ_COPY, N_OBJ_DELETE, N_OBJ_IDENTIFY, N_OBJ_MINT, N_OBJ_MOVE, N_OBJ_REVOKE,
};

/// A derived copy of `src` into the empty `dst`, with at most `rights`.
pub fn cap_copy(src: u32, dst: u32, rights: u16) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_COPY, [src as u64, dst as u64, rights as u64, 0, 0, 0]) }
}

/// As `cap_copy`, setting `badge`; only from an unbadged endpoint or
/// notification.
pub fn cap_mint(src: u32, dst: u32, rights: u16, badge: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_MINT, [src as u64, dst as u64, rights as u64, badge, 0, 0]) }
}

/// `src` to the empty `dst`; what was derived from it follows it.
pub fn cap_move(src: u32, dst: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_MOVE, [src as u64, dst as u64, 0, 0, 0, 0]) }
}

/// Empty `slot`; what was derived from it hangs off its own parent.
pub fn cap_delete(slot: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_DELETE, [slot as u64, 0, 0, 0, 0, 0]) }
}

/// Empty every slot derived from `slot`, in every process; `slot` stays.
pub fn cap_revoke(slot: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_REVOKE, [slot as u64, 0, 0, 0, 0, 0]) }
}

/// The kind, rights and badge of the capability in `slot`.
pub fn cap_identify(slot: u32) -> Result<(u8, u16, u64), i64> {
    let mut b = [0u8; 11];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let r = unsafe { call_raw(N_OBJ_IDENTIFY, [slot as u64, b.as_mut_ptr() as u64, 0, 0, 0, 0]) };
    if r < 0 {
        return Err(r);
    }
    let rights = u16::from_le_bytes([b[1], b[2]]);
    let mut badge = [0u8; 8];
    badge.copy_from_slice(&b[3..11]);
    Ok((b[0], rights, u64::from_le_bytes(badge)))
}
