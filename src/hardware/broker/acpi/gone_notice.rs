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

//! Telling a holder its device left, or that firmware is asked to eject it
//! (DGON, `dgon_wire`): one message into the inbox it reads requests on
//! (`proc.<pid>`), from sender 0. A departure is told after the revoke and
//! before the depart answers; an eject each time it is refused for the
//! holder. Best effort: a holder whose inbox is missing or full gets
//! nothing, and that is counted and said.

use super::dgon_wire::{dgon_encode, Dgon, WHY_GONE};
use crate::ipc::nonos_channel::IpcMessage;
use crate::ipc::nonos_inbox::try_enqueue_strict;
use crate::sys::serial::Line;
use core::sync::atomic::{AtomicU64, Ordering};

/// The reason of an eject notice, as a driver reads it (`eject_wire.rs`,
/// held equal by kernel_proofs).
const WHY_EJECT: u16 = 2;

static UNDELIVERED: AtomicU64 = AtomicU64::new(0);

/// A sender name with no `proc.` prefix reads as sender 0 to the receiver.
const FROM: &str = "kernel.broker";

pub(super) fn notify_gone(pid: u32, device_id: u64) {
    notify(pid, Dgon { why: WHY_GONE, device_id });
}

/// The holder is asked to give the device back, so the eject can go on.
pub(super) fn notify_eject(pid: u32, device_id: u64) {
    notify(pid, Dgon { why: WHY_EJECT, device_id });
}

fn notify(pid: u32, d: Dgon) {
    let (device_id, bytes) = (d.device_id, dgon_encode(d));
    let to = alloc::format!("proc.{}", pid);
    let sent = IpcMessage::new(FROM, &to, &bytes).ok().map(|m| try_enqueue_strict(&to, m));
    if matches!(sent, Some(Ok(()))) {
        crate::sched::wake_process(pid);
        return;
    }
    let n = UNDELIVERED.fetch_add(1, Ordering::Relaxed) + 1;
    let mut l = Line::new();
    l.str(b"[ACPI] DGON to pid ").dec(u64::from(pid)).str(b" for device=").hex(device_id);
    l.str(b" not delivered (").dec(n).str(b" so far)").end();
}
