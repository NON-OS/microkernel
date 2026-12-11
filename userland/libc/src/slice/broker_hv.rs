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
//! The Hyper-V calls over slices and arrays.

use super::super::broker::MK_HV_MESSAGE_BYTES;
use super::super::syscall::{
    call_raw, N_MK_HV_BACKDOOR, N_MK_HV_EVENTS, N_MK_HV_POST, N_MK_HV_RECV,
};
use super::out::out_value;

/// Post `msg` on `connection` as type `ty`.
pub fn hv_post(device: u64, connection: u32, ty: u32, msg: &[u8]) -> i64 {
    let args = [device, connection as u64, ty as u64, msg.as_ptr() as u64, msg.len() as u64, 0];
    // SAFETY: the kernel reads `msg` within its length, borrowed for the call.
    unsafe { call_raw(N_MK_HV_POST, args) }
}

/// The oldest message for the caller into `out`: its length, or -EAGAIN.
pub fn hv_recv(device: u64, out: &mut [u8; MK_HV_MESSAGE_BYTES]) -> i64 {
    // SAFETY: the kernel writes at most MK_HV_MESSAGE_BYTES into `out`, an
    // array of exactly that length borrowed mutably for the call.
    unsafe { call_raw(N_MK_HV_RECV, [device, out.as_mut_ptr() as u64, 0, 0, 0, 0]) }
}

/// Event flag words into `out`, at most `out.len()`: how many were written.
pub fn hv_events(device: u64, out: &mut [u64]) -> i64 {
    let args = [device, out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0];
    // SAFETY: the kernel writes at most `out.len()` words into `out`, which
    // this call borrows mutably for its whole length.
    unsafe { call_raw(N_MK_HV_EVENTS, args) }
}

/// The four answer registers of the hypervisor backdoor.
pub fn hv_backdoor(cmd: u32, arg: u32) -> Result<[u32; 4], i64> {
    out_value(N_MK_HV_BACKDOOR, [cmd as u64, arg as u64, 0, 0, 0, 0], 2)
}
