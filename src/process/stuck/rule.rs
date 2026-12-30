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

//! When a program has stopped reading its messages, and the line a
//! development kernel says of it. A program is stuck when one of its inboxes
//! holds a message that has waited `STUCK_MS` and no thread of it has taken
//! a message in that time; one that has never taken one reads none by
//! design and is never named. Each is said once until it reads again, and
//! no more than `TOLD_MAX` programs a boot. What it waits on is followed
//! `HOPS` servers deep, so a ring of waiters shows. Pure, so `kernel_proofs`
//! holds it; nothing here takes a lock or the heap.

/// How long a message may wait unread before its program is named.
pub const STUCK_MS: u64 = 5_000;
/// Programs said at most, a boot.
pub const TOLD_MAX: usize = 8;
/// Servers followed past the program named.
pub const HOPS: usize = 4;
/// Room for one line.
pub const LINE_MAX: usize = 256;

/// Whether a program is stuck at `now_ms`: its oldest unread message came at
/// `oldest_ms`, and a thread of it last took a message at `drained_ms`, None
/// for never.
pub const fn stuck(now_ms: u64, oldest_ms: u64, drained_ms: Option<u64>) -> bool {
    match drained_ms {
        Some(d) => {
            now_ms.saturating_sub(oldest_ms) >= STUCK_MS && now_ms.saturating_sub(d) >= STUCK_MS
        }
        None => false,
    }
}

/// The programs said this boot, and whether each is still stuck.
pub struct Told {
    rows: [(u32, bool); TOLD_MAX],
    count: usize,
}

impl Default for Told {
    fn default() -> Self {
        Self::new()
    }
}

impl Told {
    pub const fn new() -> Self {
        Self { rows: [(0, false); TOLD_MAX], count: 0 }
    }

    /// Whether `group`, found stuck, is said now: not while it is said
    /// already, nor once `TOLD_MAX` others have been.
    pub fn tell(&mut self, group: u32) -> bool {
        if let Some(row) = self.rows[..self.count].iter_mut().find(|r| r.0 == group) {
            let say = !row.1;
            row.1 = true;
            return say;
        }
        if self.count == TOLD_MAX {
            return false;
        }
        self.rows[self.count] = (group, true);
        self.count += 1;
        true
    }

    /// `group` read again: if it sticks once more it is said once more.
    pub fn read_again(&mut self, group: u32) {
        if let Some(row) = self.rows[..self.count].iter_mut().find(|r| r.0 == group) {
            row.1 = false;
        }
    }
}

/// The program named and the servers it waits on, `HOPS` past it at most:
/// `pids[..len]`, and whether the last waits on one already in the list.
pub fn chain(start: u32, waits_on: impl Fn(u32) -> Option<u32>) -> ([u32; HOPS + 1], usize, bool) {
    let mut pids = [0u32; HOPS + 1];
    pids[0] = start;
    let mut len = 1;
    while len <= HOPS {
        let Some(next) = waits_on(pids[len - 1]) else { return (pids, len, false) };
        if pids[..len].contains(&next) {
            return (pids, len, true);
        }
        pids[len] = next;
        len += 1;
    }
    (pids, len, false)
}

/// What one program of the chain is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hop<'a> {
    pub pid: u32,
    pub name: &'a [u8],
    pub state: &'a [u8],
    /// The system call it is in and since how long, if any.
    pub call: Option<(u32, u64)>,
    /// When its sleep ends, `(at, true)`, or `(0, false)` for a sleeper the
    /// sleep table does not hold.
    pub deadline: Option<(u64, bool)>,
    pub queued: usize,
    /// Its user RIP and RSP: at the system call it is in, else at its last
    /// interrupt in user space.
    pub user: Option<(u64, u64)>,
}

/// The line of `hops`, `waited_ms` the wait of the oldest message and
/// `inbox` the inbox it lies in, `ring` when the last waits on one before
/// it; its length in `out`.
pub fn line(
    out: &mut [u8; LINE_MAX],
    waited_ms: u64,
    inbox: &[u8],
    hops: &[Hop<'_>],
    ring: bool,
) -> usize {
    let mut w = Writer { out, n: 0 };
    w.put(b"[STUCK] unread ");
    w.dec(waited_ms);
    w.put(b" ms in ");
    w.put(inbox);
    w.put(b":");
    for (i, h) in hops.iter().enumerate() {
        w.put(if i == 0 { b" " } else { b" -> " });
        w.dec(u64::from(h.pid));
        w.put(b" ");
        w.put(h.name);
        w.put(b" ");
        w.put(h.state);
        if let Some((nr, ms)) = h.call {
            w.put(b" call ");
            w.dec(u64::from(nr));
            w.put(b" for ");
            w.dec(ms);
            w.put(b" ms");
        }
        match h.deadline {
            Some((at, true)) => {
                w.put(b" until ");
                w.dec(at);
            }
            Some((_, false)) => w.put(b" asleep with no deadline in the sleep table"),
            None => {}
        }
        w.put(b" queued ");
        w.dec(h.queued as u64);
        if let Some((rip, rsp)) = h.user {
            w.put(b" rip ");
            w.hex(rip);
            w.put(b" rsp ");
            w.hex(rsp);
        }
    }
    if ring {
        w.put(b" -> ring");
    }
    w.n
}

struct Writer<'a> {
    out: &'a mut [u8; LINE_MAX],
    n: usize,
}

impl Writer<'_> {
    fn put(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if self.n < LINE_MAX {
                self.out[self.n] = b;
                self.n += 1;
            }
        }
    }

    fn dec(&mut self, mut v: u64) {
        let mut digits = [0u8; 20];
        let mut k = digits.len();
        loop {
            k -= 1;
            digits[k] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.put(&digits[k..]);
    }

    fn hex(&mut self, v: u64) {
        self.put(b"0x");
        for shift in (0..16).rev() {
            self.put(&[b"0123456789abcdef"[((v >> (shift * 4)) & 0xf) as usize]]);
        }
    }
}
