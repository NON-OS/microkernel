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

//! Events over the bus or a channel: a holder takes its event flags and
//! signals the host on its connection.

use crate::arch::{
    hv_vmbus_channel_event, hv_vmbus_channel_of, hv_vmbus_events, hv_vmbus_signal, HV_EVENT_WORDS,
};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NODEV};
use crate::usercopy::copy_to_user;

use super::{caller, errno, Caller};

/// On the root: VMBus event flags but for the channels given to drivers,
/// up to `words` of them, each handed over and cleared. On a channel
/// record: one word, 1 if the flag of its channel was set, which is cleared.
/// How many words were written.
pub fn sys_hv_events(device_id: u64, out: u64, words: u64) -> i64 {
    let mut flags = [0u64; HV_EVENT_WORDS];
    let got = match caller(device_id) {
        Err(e) => return e,
        Ok(_) if words == 0 => 0,
        Ok(Caller::Core(_)) => {
            let n = (words.min(HV_EVENT_WORDS as u64)) as usize;
            hv_vmbus_events(&mut flags[..n])
        }
        Ok(Caller::Channel(_)) => {
            let Some(c) = hv_vmbus_channel_of(device_id) else { return ERRNO_NODEV };
            flags[0] = u64::from(hv_vmbus_channel_event(c.relid));
            1
        }
    };
    let bytes: [u8; HV_EVENT_WORDS * 8] =
        core::array::from_fn(|i| flags[i / 8].to_le_bytes()[i % 8]);
    if copy_to_user(out, &bytes[..got * 8]).is_err() {
        return ERRNO_FAULT;
    }
    got as i64
}

/// On the root: signal the host on `connection`. On the record of a channel:
/// signal on the connection the offer of the host named, and `connection` must
/// be 0.
pub fn sys_hv_signal(device_id: u64, connection: u64) -> i64 {
    let connection = match caller(device_id) {
        Err(e) => return e,
        Ok(Caller::Core(_)) => match u32::try_from(connection) {
            Ok(c) => c,
            Err(_) => return ERRNO_INVAL,
        },
        Ok(Caller::Channel(_)) if connection != 0 => return ERRNO_INVAL,
        Ok(Caller::Channel(_)) => match hv_vmbus_channel_of(device_id) {
            Some(c) => c.connection,
            None => return ERRNO_NODEV,
        },
    };
    match hv_vmbus_signal(connection) {
        Ok(()) => 0,
        Err(e) => errno(e),
    }
}
