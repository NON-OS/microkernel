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

//! What a timed wait that ran late says: how far past its deadline the sweep
//! woke it, how long it then waited to run, and how much of that time the
//! host held the CPU it slept on. Pure, for the proofs.

extern crate alloc;

use alloc::vec::Vec;

/// Lateness, deadline to running again, past which a wait is said.
pub(super) const SAID_PAST_MS: u64 = 10;
/// Lines said in one boot at most.
pub(super) const SAID_LINES: u32 = 32;
const NS_PER_MS: u64 = 1_000_000;

/// One timed wait, from its sleep to its run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reading {
    pub(super) deadline_ms: u64,
    pub(super) woken_ns: u64,
    pub(super) ran_ns: u64,
    pub(super) slept_cpu: u32,
    pub(super) ran_cpu: u32,
    /// What the host took from the CPU it slept on, sleep to run; none with
    /// no steal record.
    pub(super) stolen_ns: Option<u64>,
}

/// The same wait in whole milliseconds past its deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Late {
    pub(super) woken_ms: u64,
    pub(super) queued_ms: u64,
    pub(super) stolen_ms: Option<u64>,
}

pub(super) fn late(r: &Reading) -> Late {
    let deadline_ns = r.deadline_ms.saturating_mul(NS_PER_MS);
    Late {
        woken_ms: r.woken_ns.saturating_sub(deadline_ns) / NS_PER_MS,
        queued_ms: r.ran_ns.saturating_sub(r.woken_ns.max(deadline_ns)) / NS_PER_MS,
        stolen_ms: r.stolen_ns.map(|s| s / NS_PER_MS),
    }
}

/// Whether the wait ran far enough past its deadline to be said.
pub(super) fn said(l: &Late) -> bool {
    l.woken_ms + l.queued_ms > SAID_PAST_MS
}

/// Whose time it was: the host held the CPU for at least half of the
/// lateness, or it did not, or there is no steal record to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Whose {
    Host,
    Guest,
    Unread,
}

pub(super) fn whose(l: &Late) -> Whose {
    match l.stolen_ms {
        None => Whose::Unread,
        Some(s) if 2 * s >= l.woken_ms + l.queued_ms => Whose::Host,
        Some(_) => Whose::Guest,
    }
}

fn dec(out: &mut Vec<u8>, mut n: u64) {
    let mut digits = [0u8; 20];
    let mut k = digits.len();
    loop {
        k -= 1;
        digits[k] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[k..]);
}

/// The serial line of a wait said, without its end of line.
pub(super) fn line(pid: u32, r: &Reading) -> Vec<u8> {
    let l = late(r);
    let mut out = Vec::from(&b"[SCHED] timed wait of pid "[..]);
    dec(&mut out, pid as u64);
    out.extend_from_slice(b" ran ");
    dec(&mut out, l.woken_ms + l.queued_ms);
    out.extend_from_slice(b" ms past its deadline: woken ");
    dec(&mut out, l.woken_ms);
    out.extend_from_slice(b" ms late on cpu ");
    dec(&mut out, r.slept_cpu as u64);
    out.extend_from_slice(b", then ");
    dec(&mut out, l.queued_ms);
    out.extend_from_slice(b" ms to run on cpu ");
    dec(&mut out, r.ran_cpu as u64);
    match l.stolen_ms {
        Some(s) => {
            out.extend_from_slice(b"; the host held cpu ");
            dec(&mut out, r.slept_cpu as u64);
            out.extend_from_slice(b" for ");
            dec(&mut out, s);
            out.extend_from_slice(b" ms of it");
        }
        None => out.extend_from_slice(b"; no steal record"),
    }
    out.extend_from_slice(match whose(&l) {
        Whose::Host => b" (the host)",
        Whose::Guest => b" (not the host)",
        Whose::Unread => b"",
    });
    out
}
