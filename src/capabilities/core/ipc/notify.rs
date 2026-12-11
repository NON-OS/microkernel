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

//! Notifications, as `Formal.Cap` `signal` and `wait` steps: `signal`
//! ORs bits into the word of a notification, `wait` takes the word and clears
//! it. Neither blocks here; a thread that waits for a signal sleeps in the
//! scheduler and calls `wait` again when one comes.

use alloc::vec;
use alloc::vec::Vec;

use super::super::slot::{get, handle_ok, live};
use super::super::types::{Cap, Handle, Pid, SlotRef, Table, KIND_NOTIFICATION};
use super::rule::tick;
use super::types::{ix, Ipc, IpcError};

/// The rights of a notification capability: signal it, wait on it.
pub const RIGHT_SIGNAL: u16 = 1 << 0;
pub const RIGHT_WAIT: u16 = 1 << 1;

/// Every notification word of pending bits, by notification object id.
pub struct Notes {
    pub word: Vec<u64>,
}

impl Notes {
    /// `n` notifications, none pending.
    pub fn new(n: usize) -> Notes {
        Notes { word: vec![0; n] }
    }
}

/// The notification capability at `caller` handle `h`, holding `right`.
fn notification(tables: &[Table], ipc: &Ipc, notes: &Notes, caller: Pid, h: Handle, right: u16) -> Result<Cap, IpcError> {
    let s = ipc.space_of(caller);
    if !live(tables, s) {
        return Err(IpcError::NoCaller);
    }
    if !ipc.running(caller) {
        return Err(IpcError::NotRunning);
    }
    if !handle_ok(tables, s, h) {
        return Err(IpcError::BadHandle);
    }
    let k = get(tables, SlotRef { pid: s, handle: h }).ok_or(IpcError::Empty)?;
    if k.kind != KIND_NOTIFICATION || ix(k.object) >= notes.word.len() {
        return Err(IpcError::NotNotification);
    }
    if k.rights & right == 0 {
        return Err(IpcError::NoRight);
    }
    Ok(k)
}

/// OR `bits`, and the badge of the capability at `caller` handle `h`,
/// into the word of its notification: the badge tells one signaller from
/// another, as `Formal.Cap.Step.signal` has it.
pub fn signal(tables: &[Table], ipc: &Ipc, notes: &mut Notes, clock: &mut u64, caller: Pid, h: Handle, bits: u64) -> Result<(), IpcError> {
    let k = notification(tables, ipc, notes, caller, h, RIGHT_SIGNAL)?;
    let next = tick(clock)?;
    notes.word[ix(k.object)] |= bits | k.badge;
    *clock = next;
    Ok(())
}

/// Take the pending bits of the notification at `caller` handle `h` and
/// clear them; 0 when none were pending.
pub fn wait(tables: &[Table], ipc: &Ipc, notes: &mut Notes, clock: &mut u64, caller: Pid, h: Handle) -> Result<u64, IpcError> {
    let k = notification(tables, ipc, notes, caller, h, RIGHT_WAIT)?;
    let next = tick(clock)?;
    let got = notes.word[ix(k.object)];
    notes.word[ix(k.object)] = 0;
    *clock = next;
    Ok(got)
}
