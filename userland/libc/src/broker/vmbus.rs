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

//! The calls of VMBus on the Hyper-V SynIC, on a record the caller holds
//! claimed. On the VMBus root, the core keeps the bus. On a channel record
//! (`mk_hv_channel`), its driver drives that channel alone: it posts the
//! channel open, close and GPADLs (connection 0), takes the host answers
//! for it, takes its event flag and signals the host on it.

use crate::syscall::{
    call_raw, N_MK_HV_CHANNEL, N_MK_HV_EVENTS, N_MK_HV_POST, N_MK_HV_RECV, N_MK_HV_SIGNAL,
};

/// The record of the VMBus root: Microsoft vendor id and "VB".
pub const MK_VMBUS_VENDOR: u16 = 0x1414;
pub const MK_VMBUS_DEVICE: u16 = 0x5642;
/// The record of a channel (vendor `MK_VMBUS_VENDOR`), by interface. Its
/// `irq_source` is the relid of the channel.
pub const MK_VMBUS_CHANNEL_NETWORK: u16 = 0x4E45;
pub const MK_VMBUS_CHANNEL_SCSI: u16 = 0x5343;
pub const MK_VMBUS_CHANNEL_IDE: u16 = 0x4944;
pub const MK_VMBUS_CHANNEL_KEYBOARD: u16 = 0x4B42;
pub const MK_VMBUS_CHANNEL_MOUSE: u16 = 0x4D53;
pub const MK_VMBUS_CHANNEL_VIDEO: u16 = 0x5644;
/// A SynIC message, header and payload.
pub const MK_HV_MESSAGE_BYTES: usize = 256;
/// The event flag words the SINT of VMBus has.
pub const MK_HV_EVENT_WORDS: usize = 32;

/// Post a channel message to the host: 0, -EAGAIN when the host has no room
/// now (or a channel still being torn down), -EPERM for a page not held on
/// the record, -ENOENT for another channel message or a live GPADL id,
/// -EINVAL for a message this caller may not send.
#[no_mangle]
pub extern "C" fn mk_hv_post(
    device_id: u64,
    connection: u32,
    ty: u32,
    buf: *const u8,
    len: usize,
) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_HV_POST, [device_id, connection as u64, ty as u64, buf as u64, len as u64, 0]) }
}

/// The oldest message from the host for the caller into `out`, header and
/// payload: its length, or -EAGAIN. On the record of a channel, the host
/// answers for that channel alone.
#[no_mangle]
pub extern "C" fn mk_hv_recv(device_id: u64, out: *mut [u8; MK_HV_MESSAGE_BYTES]) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_HV_RECV, [device_id, out as u64, 0, 0, 0, 0]) }
}

/// On the root: VMBus event flags but for channels given to drivers, up
/// to `words`, each handed over and cleared. On the record of a channel: one
/// word, 1 if its flag was set. How many words were written.
#[no_mangle]
pub extern "C" fn mk_hv_events(device_id: u64, out: *mut u64, words: usize) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_HV_EVENTS, [device_id, out as u64, words as u64, 0, 0, 0]) }
}

/// Signal the host. On the root, on `connection`; on the record of a channel, on
/// the connection the host named for it, with `connection` 0.
#[no_mangle]
pub extern "C" fn mk_hv_signal(device_id: u64, connection: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_HV_SIGNAL, [device_id, connection as u64, 0, 0, 0, 0]) }
}

/// Give the channel the host offered as `relid` a record of its own, for
/// its driver to claim: the record id, or -ENOENT for no such offer,
/// -EBUSY for one already given, -EPERM for a host service no driver may be
/// given. The holder of the VMBus root alone.
#[no_mangle]
pub extern "C" fn mk_hv_channel(root_device_id: u64, relid: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_HV_CHANNEL, [root_device_id, relid as u64, 0, 0, 0, 0]) }
}
