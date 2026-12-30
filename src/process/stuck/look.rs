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

//! The look a development kernel takes once a second, from the timer of the
//! boot CPU: every program whose inbox holds a message unread for
//! `STUCK_MS` while no thread of it has read one is said once (rule.rs),
//! with the servers it waits on. Everything is only tried, never waited
//! for, and the line is built in a fixed buffer and written with the
//! try-only writer: the CPU it runs on may have interrupted a holder of any
//! of these locks.

use spin::Mutex;

use super::record;
use super::rule::{chain, line, stuck, Hop, Told, HOPS, LINE_MAX};
use crate::process::core::{ProcessState, PROCESS_TABLE};

/// Programs looked at in one pass, at most.
const SEEN_MAX: usize = 32;
const NAME_MAX: usize = 24;
/// The inbox named in the line: `proc.<pid>` and the like fit.
const INBOX_MAX: usize = 32;

/// The name of an inbox, kept without the heap.
#[derive(Clone, Copy)]
struct Inbox([u8; INBOX_MAX], usize);

impl Inbox {
    fn of(name: &str) -> Self {
        let n = name.len().min(INBOX_MAX);
        let mut b = [0u8; INBOX_MAX];
        b[..n].copy_from_slice(&name.as_bytes()[..n]);
        Inbox(b, n)
    }
}

static TOLD: Mutex<Told> = Mutex::new(Told::new());

/// The program `pid` belongs to: its thread group, or itself.
fn group_of(pid: u32) -> u32 {
    match PROCESS_TABLE.try_find_by_pid(pid) {
        Some(Some(pcb)) => match pcb.thread_group_id() {
            0 => pid,
            g => g,
        },
        _ => pid,
    }
}

/// When a thread of `group` last took a message.
fn group_drained(group: u32) -> Option<u64> {
    let mut last = None;
    record::each_pid(|pid| {
        if let Some(at) = record::drained_at(pid) {
            if group_of(pid) == group && last.is_none_or(|l| at > l) {
                last = Some(at);
            }
        }
    });
    last
}

pub fn look() {
    let Some(mut told) = TOLD.try_lock() else { return };
    let now = crate::time::timestamp_millis();
    // The oldest unread message of each program, the pid whose inbox holds
    // it, and that inbox.
    let mut seen = [(0u32, u64::MAX, 0u32, Inbox([0; INBOX_MAX], 0)); SEEN_MAX];
    let mut count = 0;
    crate::ipc::nonos_inbox::stuck_scan::each_waiting(|owner, oldest, _, name| {
        let group = group_of(owner);
        match seen[..count].iter_mut().find(|s| s.0 == group) {
            Some(s) if oldest < s.1 => *s = (group, oldest, owner, Inbox::of(name)),
            Some(_) => {}
            None if count < SEEN_MAX => {
                seen[count] = (group, oldest, owner, Inbox::of(name));
                count += 1;
            }
            None => {}
        }
    });
    for &(group, oldest, owner, inbox) in &seen[..count] {
        if !stuck(now, oldest, group_drained(group)) {
            told.read_again(group);
            continue;
        }
        if told.tell(group) {
            say(now, now.saturating_sub(oldest), owner, &inbox.0[..inbox.1]);
        }
    }
}

fn say(now: u64, waited: u64, owner: u32, inbox: &[u8]) {
    let (pids, len, ring) = chain(owner, crate::syscall::microkernel::ipc::waits_on);
    let mut names = [[0u8; NAME_MAX]; HOPS + 1];
    let mut name_len = [0usize; HOPS + 1];
    let mut states: [&[u8]; HOPS + 1] = [b"gone"; HOPS + 1];
    for i in 0..len {
        if let Some(Some(pcb)) = PROCESS_TABLE.try_find_by_pid(pids[i]) {
            if let Some(name) = pcb.name.try_lock() {
                let n = name.len().min(NAME_MAX);
                names[i][..n].copy_from_slice(&name.as_bytes()[..n]);
                name_len[i] = n;
            }
            states[i] = pcb.state.try_lock().map_or(b"busy", |s| state_word(&s));
        }
    }
    let mut queued = [0usize; HOPS + 1];
    crate::ipc::nonos_inbox::stuck_scan::each_waiting(|o, _, n, _| {
        if let Some(i) = pids[..len].iter().position(|&p| p == o) {
            queued[i] += n;
        }
    });
    let mut hops =
        [Hop { pid: 0, name: &[], state: b"", call: None, deadline: None, queued: 0, user: None };
            HOPS + 1];
    for i in 0..len {
        let pid = pids[i];
        let deadline = crate::process::scheduler::dispatch::deadline_of(pid);
        hops[i] = Hop {
            pid,
            name: &names[i][..name_len[i]],
            state: states[i],
            call: record::call_of(pid).map(|(nr, since)| (nr, now.saturating_sub(since))),
            deadline: match (deadline, states[i] == b"sleeping") {
                (Some(at), _) => Some((at, true)),
                (None, true) => Some((0, false)),
                (None, false) => None,
            },
            queued: queued[i],
            user: record::user_of(pid),
        };
    }
    let mut out = [0u8; LINE_MAX];
    let n = line(&mut out, waited, inbox, &hops[..len], ring);
    let _ = crate::sys::serial::core::try_write_line(&out[..n]);
}

fn state_word(s: &ProcessState) -> &'static [u8] {
    match s {
        ProcessState::New => b"new",
        ProcessState::Ready => b"ready",
        ProcessState::Running => b"running",
        ProcessState::Sleeping => b"sleeping",
        ProcessState::Stopped => b"stopped",
        ProcessState::Zombie(_) | ProcessState::Terminated(_) => b"ended",
    }
}
