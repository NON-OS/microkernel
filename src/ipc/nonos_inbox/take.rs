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

//! Taking from an inbox as a stream: at most a given number of bytes from
//! the front, the rest of a longer message kept first in line.

extern crate alloc;

mod first;

use alloc::vec::Vec;

use super::registry::REGISTRY;
use crate::ipc::nonos_channel::IpcMessage;

/// Take at most `max` bytes from the front of `module`, as a stream: the
/// rest of a longer message stays first in line for the next take, so no
/// byte is dropped. The kernel copies of what was split are zeroed. The
/// registry is held for writing throughout, so no other reader or writer
/// sees the queue while it is put back together. `None` when the inbox is
/// missing or empty.
///
/// The bytes taken are the message's own, cut down to `max`, and the queue
/// is put back in order in place, so the only memory a split asks the heap
/// for is the remainder. That one is asked for fallibly: the message can
/// be a megabyte, and an allocation the heap refuses outright ends in the
/// OOM path, which powers the machine off.
pub fn take_front(module: &str, max: usize) -> Option<Vec<u8>> {
    let reg = REGISTRY.write();
    let inbox = reg.map.get(module)?;
    let mut msg = next_current(inbox)?;
    if msg.data.len() <= max {
        return Some(core::mem::take(&mut msg.data));
    }
    let rest = IpcMessage::with_timestamp(&msg.from, &msg.to, &msg.data[max..], msg.timestamp_ms)
        .map(|mut r| {
            r.stamp = msg.stamp;
            r
        });
    crate::crypto::secure_zero(&mut msg.data[max..]);
    msg.data.truncate(max);
    let head = core::mem::take(&mut msg.data);
    /*
     * The queue held `msg` and everything still behind it, so the remainder
     * fits back in, by count and by bytes: the registry is held for writing,
     * so no other enqueue anywhere took the bytes the dequeue gave back. A
     * remainder the heap cannot spare, or one unbuildable without the IPC
     * secret, is lost; say so.
     */
    let Ok(rest) = rest else {
        crate::sys::serial::print(b"[INBOX] remainder of a split message lost\n");
        return Some(head);
    };
    first::put_first(
        inbox.len(),
        rest,
        || inbox.dequeue(),
        |m| inbox.try_enqueue(m),
        |mut lost| crate::crypto::secure_zero(&mut lost.data),
    );
    Some(head)
}

/*
 * The next message still under the current workbench generation of its sender.
 * One queued by a member before its workbench was revoked or paused is
 * wiped and passed over, so the receiver never sees it.
 */
pub(super) fn next_current(inbox: &super::inbox::Inbox) -> Option<IpcMessage> {
    loop {
        let mut msg = inbox.dequeue()?;
        if crate::security::workbench::gate::current(msg.stamp) {
            return Some(msg);
        }
        crate::crypto::secure_zero(&mut msg.data);
    }
}
