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

//! The share of the serial console each program has for what it writes
//! there, MkDebug and a stdout mirrored to serial alike: so many bytes a
//! window, its own, so that a program writing without end can not wrap the
//! log tail (sys/serial/tail.rs) over the lines of the others. What goes
//! past the share is not echoed, and counted; when its next window opens
//! the count is said once, before the write that opens it. A count no next
//! window says is said when its slot goes to another program, and when its
//! program ends (`ended`), once, naming that program.
//!
//! Held to its bounds by kernel_proofs (serial_share_tests.rs) and the
//! serial_share fuzz target.

/// The bytes a program may echo a window: a quarter of the log tail, so no
/// one program writes a tail's worth in under four windows.
pub const SHARE: usize = 16 * 1024;
/// The length of a window.
pub const WINDOW_MS: u64 = 10_000;
/// The programs held apart; past them, the last slot is shared.
pub const SLOTS: usize = 32;

#[derive(Clone, Copy)]
struct Slot {
    group: u32,
    window: u64,
    sent: usize,
    held: u64,
}

/// What a write comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echo {
    /// Echoed.
    Write,
    /// Echoed, after a line that says the program `0` had this many bytes
    /// not echoed in its last window.
    After(u32, u64),
    /// Over the share: not echoed.
    Not,
}

pub struct Quota {
    slots: [Option<Slot>; SLOTS],
    /// The count of the program whose slot the last write took, to be said.
    orphan: Option<(u32, u64)>,
}

impl Quota {
    pub const fn new() -> Self {
        Quota { slots: [None; SLOTS], orphan: None }
    }

    /// The program whose slot the last `admit` gave to another, and the
    /// bytes it lost past its share that no window of its own said; once.
    pub(super) fn orphaned(&mut self) -> Option<(u32, u64)> {
        self.orphan.take()
    }

    /// The program `group` ended: its slot goes, and the bytes it lost past
    /// its share that no window said are returned, once.
    pub(super) fn ended(&mut self, group: u32) -> Option<u64> {
        let at = self.slots.iter().position(|s| s.is_some_and(|s| s.group == group))?;
        let held = self.slots[at].take().map_or(0, |s| s.held);
        (held > 0).then_some(held)
    }

    /// Whether `len` bytes the program `group` writes at `now_ms` are
    /// echoed. A program has its own slot, or a free one, or one whose
    /// window has closed; past those it shares the last slot and its share
    /// with whoever holds it, so more programs than slots take no more than
    /// one share between them.
    pub fn admit(&mut self, group: u32, len: usize, now_ms: u64) -> Echo {
        let window = now_ms / WINDOW_MS;
        let own = self.slots.iter().position(|s| s.is_some_and(|s| s.group == group));
        let free = || self.slots.iter().position(|s| s.is_none_or(|s| s.window < window));
        let taken = || {
            free().map(|i| {
                let gone = self.slots[i].filter(|s| s.held > 0).map(|s| (s.group, s.held));
                (i, gone, Some(Slot { group, window, sent: 0, held: 0 }))
            })
        };
        let picked = own.map(|i| (i, None, self.slots[i])).or_else(taken);
        if let Some((_, Some(gone), _)) = picked {
            self.orphan = Some(gone);
        }
        let (at, mut slot) = match picked.map(|(i, _, s)| (i, s)) {
            Some((i, Some(slot))) => (i, slot),
            _ => match self.slots[SLOTS - 1] {
                Some(shared) => (SLOTS - 1, shared),
                None => (SLOTS - 1, Slot { group, window, sent: 0, held: 0 }),
            },
        };
        let mut said = None;
        if slot.window != window {
            said = (slot.held > 0).then_some((slot.group, slot.held));
            slot = Slot { group: slot.group, window, sent: 0, held: 0 };
        }
        let echo = if slot.sent.saturating_add(len) <= SHARE {
            slot.sent += len;
            said.map_or(Echo::Write, |(g, n)| Echo::After(g, n))
        } else {
            let carried = said.map_or(0, |(_, n)| n);
            slot.held = slot.held.saturating_add(carried).saturating_add(len as u64);
            Echo::Not
        };
        self.slots[at] = Some(slot);
        echo
    }
}
