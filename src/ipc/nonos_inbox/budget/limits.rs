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


//! The byte limits, the cost of a message and the sender it is charged to.

pub(crate) const TOTAL_BYTES_MAX: usize = 96 << 20;
pub(crate) const INBOX_BYTES_MAX: usize = 16 << 20;
pub(crate) const SHARE_BYTES_MAX: usize = INBOX_BYTES_MAX / 2;
/// What one thread group may have waiting in inboxes its own threads own,
/// across every one of them: one share of one inbox.
pub(crate) const OWN_BYTES_MAX: usize = SHARE_BYTES_MAX;

/// What every inbox together may hold on a kernel heap of `heap` bytes: half
/// the heap, and never more than TOTAL_BYTES_MAX. A heap not yet measured
/// (0) is held to TOTAL_BYTES_MAX alone.
pub(crate) fn total_cap(heap: usize) -> usize {
    if heap == 0 {
        TOTAL_BYTES_MAX
    } else {
        TOTAL_BYTES_MAX.min(heap / 2)
    }
}

/// What every inbox together may hold right now: `total_cap` of a heap of
/// `heap` bytes, and no more than leaves `floor` of its `free` bytes free.
/// `total` is what the inboxes already hold. The fixed cap alone let IPC take
/// the heap to its floor when the rest of the kernel already held most of
/// it, and the next allocation that could not fail halted the machine
/// (NKA-2026-137).
pub(crate) fn cap_now(heap: usize, free: usize, floor: usize, total: usize) -> usize {
    total_cap(heap).min(total.saturating_add(free.saturating_sub(floor)))
}

/// What a queued message holds beyond its payload and names: its envelope
/// and its place in the queue.
pub(crate) const MESSAGE_OVERHEAD: usize = 128;

/// What a message carrying `bytes` (payload and both names) is charged while
/// it waits.
pub(crate) fn cost(bytes: usize) -> usize {
    bytes.saturating_add(MESSAGE_OVERHEAD)
}

/// The pid the kernel stamped on a message as `proc.<pid>`, or 0 for a
/// message the kernel sent under a name of its own.
pub(crate) fn sender_of(from: &str) -> u32 {
    from.strip_prefix("proc.").and_then(|s| s.parse::<u32>().ok()).map_or(0, |pid| pid)
}
