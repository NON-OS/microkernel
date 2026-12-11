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

//! VMBus through the SynIC. Each call needs Driver.
//!
//! - The VMBus core, holding the VMBus root, keeps the bus. It posts the
//!   bus messages (`MkHvPost`) and takes the host (`MkHvRecv`), and takes
//!   the event flags of channels no driver has (`MkHvEvents`). With
//!   `MkHvChannel` it gives a channel the host offered a record of its own.
//! - The driver of a channel, holding that record, drives its channel alone. It
//!   posts the channel open, close and GPADLs (`MkHvPost`), its frames held
//!   on its record, and takes the answers of the host for it (`MkHvRecv`). It also
//!   takes its event flag (`MkHvEvents`) and signals the host on the
//!   the connection of the channel (`MkHvSignal`).
//!
//! What the host sends keeps the kernel table of channels. A withdrawn
//! channel record leaves, and pages kept for a released channel go once
//! the host has torn its GPADLs down.

use crate::arch::{
    hv_vmbus_bind, hv_vmbus_channel_device, hv_vmbus_retires, HvRetire, HvVmbusError,
    HV_MESSAGE_BYTES,
};
use crate::capabilities::Capability;
use crate::hardware::broker::{
    register_vmbus_channel, retire_all_vmbus_channels, retire_vmbus_channel, settle_vmbus_channel,
    vmbus_channel_held_by, vmbus_held_by,
};
use crate::process::{caps, current_pid};
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_BUSY, ERRNO_INVAL, ERRNO_IO, ERRNO_NODEV, ERRNO_NOENT, ERRNO_NOMEM,
    ERRNO_PERM,
};

mod events;
mod messages;

pub use events::{sys_hv_events, sys_hv_signal};
pub use messages::{sys_hv_post, sys_hv_recv};

/// The largest payload a SynIC message carries.
const PAYLOAD_MAX: usize = HV_MESSAGE_BYTES - 16;

/// Who called, on what.
enum Caller {
    /// The VMBus core, on the root.
    Core(u32),
    /// The driver of a channel, on its record.
    Channel(u32),
}

fn driver() -> Result<u32, i64> {
    let pid = current_pid().ok_or(ERRNO_PERM)?;
    if !caps::has(pid, Capability::Driver.bit()) {
        return Err(ERRNO_PERM);
    }
    Ok(pid)
}

fn core(device_id: u64) -> Result<u32, i64> {
    let pid = driver()?;
    if !vmbus_held_by(pid, device_id) {
        return Err(ERRNO_PERM);
    }
    Ok(pid)
}

fn caller(device_id: u64) -> Result<Caller, i64> {
    let pid = driver()?;
    if vmbus_held_by(pid, device_id) {
        Ok(Caller::Core(pid))
    } else if vmbus_channel_held_by(pid, device_id) {
        Ok(Caller::Channel(pid))
    } else {
        Err(ERRNO_PERM)
    }
}

fn errno(e: HvVmbusError) -> i64 {
    match e {
        HvVmbusError::NoSynic => ERRNO_NODEV,
        HvVmbusError::Refused => ERRNO_INVAL,
        HvVmbusError::NotHeld => ERRNO_PERM,
        HvVmbusError::NoChannel | HvVmbusError::Unknown => ERRNO_NOENT,
        HvVmbusError::Busy => ERRNO_AGAIN,
        HvVmbusError::Failed => ERRNO_IO,
        HvVmbusError::Bound => ERRNO_BUSY,
        HvVmbusError::Interface => ERRNO_PERM,
    }
}

/// The broker work what the host sent left: withdrawn channels' records
/// retired, released channels' kept pages settled.
fn settle_retires() {
    for r in hv_vmbus_retires() {
        match r {
            HvRetire::None => {}
            HvRetire::Record(r) => retire_vmbus_channel(r),
            HvRetire::All => retire_all_vmbus_channels(),
            HvRetire::Settle(r) => settle_vmbus_channel(r),
        }
    }
}

/// Give the channel the host offered as `relid` a record of its own, for
/// its driver to claim: the record id. Only for a relid offered and not
/// withdrawn, not already given, of an interface a driver may be given.
pub fn sys_hv_channel(root: u64, relid: u64) -> i64 {
    if let Err(e) = core(root) {
        return e;
    }
    let Ok(relid) = u32::try_from(relid) else { return ERRNO_INVAL };
    let device = match hv_vmbus_channel_device(relid) {
        Ok(d) => d,
        Err(e) => return errno(e),
    };
    let Some(record) = register_vmbus_channel(device, relid) else { return ERRNO_NOMEM };
    match hv_vmbus_bind(relid, record) {
        Ok(_) => record as i64,
        Err(e) => {
            retire_vmbus_channel(record);
            errno(e)
        }
    }
}
