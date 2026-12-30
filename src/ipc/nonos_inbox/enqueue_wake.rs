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

//! Who a delivery wakes. A receiver reads its wake token, finds its inbox
//! empty, and sleeps unless the token moved (recv_inbox.rs); that is safe
//! only if every message put in its inbox moves the token afterwards. The
//! senders that queued through `try_enqueue_strict` and woke nobody broke
//! it: a window instance asleep in its first receive before init queued its
//! focus frame (init/instance_spawn/boot_frame.rs) slept on that frame for
//! good, attested and on the run queue, and never said a word. So the
//! enqueue itself wakes the owner, and no sender can leave it out.

/// The owner of the inbox the message went into, to be woken: a pid, not
/// the kernel, and only when the message went in.
pub(crate) const fn woken(owner: u32, kernel_owner: u32, sent: bool) -> Option<u32> {
    if sent && owner != kernel_owner {
        Some(owner)
    } else {
        None
    }
}
