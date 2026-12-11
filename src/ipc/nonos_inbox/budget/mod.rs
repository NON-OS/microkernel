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


//! How many bytes the kernel holds queued in IPC inboxes, and the rule a
//! message must pass to be held.
//!
//! An inbox counted messages only: 1024 of up to 1 MiB each is a gigabyte
//! held in a 256 MiB kernel heap, and a heap that runs out halts the
//! machine. Any capsule that could send to an inbox, its own included, could
//! do that. Now every inbox together holds at most TOTAL_BYTES_MAX, one inbox
//! at most INBOX_BYTES_MAX, and one sender at most SHARE_BYTES_MAX of any one
//! inbox bytes and half of its slots, so one sender that floods a service
//! leaves the other half of its inbox to the rest, whether it floods with
//! large messages or with many small ones. Two senders flooding together
//! can still fill an inbox between them, and the total is shared by every
//! inbox; the share bounds one sender, not a coalition. A message past any
//! of them is refused as a full queue (EAGAIN or EBUSY to the sender), which
//! a sender already meets when an inbox holds all of its messages.
//!
//! A sender is a thread group, not a pid: every thread is its own pid, and a
//! share per thread let one capsule hold the every slot of an inbox by sending
//! from enough threads (NKA-2026-007). The inbox says which group a message
//! was charged to, and gives it back to that group however long the message
//! waited.
//!
//! Two more bounds hold the total itself (NKA-2026-008):
//!
//! - every inbox together holds at most `total_cap` of the kernel heap: half
//!   of it, and never past TOTAL_BYTES_MAX. On a small machine the heap is
//!   96 MiB, and a total equal to it let IPC alone empty the heap;
//! - what a thread group has waiting in inboxes its own threads own, across
//!   all of them, is at most OWN_BYTES_MAX. The inbox of a thread serves no
//!   endpoint, so a capsule could send into a dozen of its own threads'
//!   inboxes, never read them, and hold the whole total, refusing IPC to
//!   everyone else.
//!
//! There is deliberately no cap on what one sender has waiting across every
//! inbox: replies wait in the inbox of the client that asked, so such a cap
//! would let a client that never reads its replies spend a server whole
//! allowance and cut every other client off. A flooder reaches only the
//! inboxes its peer list allows and holds at most half of each. The kernel
//! own messages (sender 0) count against the inbox and the total only.

extern crate alloc;

mod held;
mod held_release;
mod limits;
mod own;

pub(crate) use held::Held;
pub(crate) use limits::*;
pub(crate) use own::Own;
