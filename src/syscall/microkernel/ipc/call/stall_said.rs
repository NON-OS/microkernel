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
//! What a starved call leaves to read, in a development kernel alone
//! (capsule-serial-debug): with the line that a call to a server went
//! unanswered, a line of what the kernel can see of that server. Whether
//! the request is still in its inbox, how deep the inbox is and how old its
//! oldest message; the state of the server, and for a sleeper its deadline,
//! the CPU it slept on and whether the sweep woke it; and the last reply of
//! that server the kernel did not deliver since the request, with why. Each
//! is read under its own lock, never two at once. A few lines a boot.

use core::sync::atomic::{AtomicU32, Ordering};

use spin::Mutex;

use crate::services::registry::ServiceEndpoint;

/// The lines a boot says at most.
const LINES_MOST: u32 = 12;
static LINES: AtomicU32 = AtomicU32::new(0);

/// Why a reply was not delivered: no pending entry owed it (dropped, and the
/// server told 0), or the errno of its delivery.
#[derive(Clone, Copy)]
pub(crate) enum Undelivered {
    NoEntry,
    Errno(i64),
}

const KEPT: usize = 16;
/// The last undelivered reply of each server seen lately: pid, why, when.
static UNDELIVERED: Mutex<[(u32, Option<Undelivered>, u64); KEPT]> =
    Mutex::new([(0, None, 0); KEPT]);

/// `server` did not have a reply delivered, for `why`.
pub(crate) fn undelivered(server: u32, why: Undelivered) {
    if !cfg!(feature = "capsule-serial-debug") || server == 0 {
        return;
    }
    let now = crate::time::timestamp_millis();
    let mut table = UNDELIVERED.lock();
    let at = table.iter().position(|e| e.0 == server).unwrap_or_else(|| {
        table.iter().enumerate().min_by_key(|(_, e)| e.2).map(|(i, _)| i).unwrap_or(0)
    });
    table[at] = (server, Some(why), now);
}

fn last_undelivered(server: u32) -> Option<(Undelivered, u64)> {
    let table = UNDELIVERED.lock();
    table.iter().find(|e| e.0 == server).and_then(|e| e.1.map(|w| (w, e.2)))
}

/// The call of `caller` with `token` to `endpoint` went unanswered after it
/// waited `waited_ms`: what the kernel sees of the server, in a line.
pub(super) fn starved(endpoint: &ServiceEndpoint, caller: u32, token: u64, waited_ms: u64) {
    if !cfg!(feature = "capsule-serial-debug")
        || LINES.fetch_add(1, Ordering::Relaxed) >= LINES_MOST
    {
        return;
    }
    let now = crate::time::timestamp_millis();
    let asked = now.saturating_sub(waited_ms);
    let server = endpoint.pid;
    let inbox = crate::syscall::microkernel::stack_name::StackName::proc(server);
    let probe = crate::ipc::nonos_inbox::probe(inbox.as_str(), token);
    let state =
        crate::process::PROCESS_TABLE.find_by_pid(server).map(|p| state_word(&p.state.lock()));
    let wait = crate::process::scheduler::dispatch::wait_reading(server);
    let refused = last_undelivered(server).filter(|(_, at)| *at >= asked);

    let mut l = crate::sys::serial::Line::new();
    l.str(b"[DIAG] ipc.call starved: caller ").dec(u64::from(caller)).str(b" server ");
    l.str(endpoint.name.as_bytes()).str(b" pid ").dec(u64::from(server));
    match probe {
        Some((depth, oldest, holds)) => {
            l.str(if holds { b"; request still queued" } else { b"; request taken" });
            l.str(b"; inbox ").dec(depth as u64);
            if let Some(at) = oldest {
                l.str(b", oldest ").dec(now.saturating_sub(at)).str(b" ms");
            }
        }
        None => {
            l.str(b"; no inbox");
        }
    }
    l.str(b"; state ").str(state.unwrap_or(b"gone"));
    if let Some((deadline, cpu, woken_ns)) = wait {
        l.str(b"; last wait cpu ").dec(u64::from(cpu));
        if deadline >= now {
            l.str(b" until +").dec(deadline - now).str(b" ms");
        } else {
            l.str(b" deadline -").dec(now - deadline).str(b" ms");
        }
        l.str(if woken_ns == 0 { b" not woken by the sweep" } else { b" woken by the sweep" });
    }
    match refused {
        Some((Undelivered::NoEntry, at)) => {
            l.str(b"; a reply dropped, no entry owed, ")
                .dec(now.saturating_sub(at))
                .str(b" ms ago");
        }
        Some((Undelivered::Errno(e), at)) => {
            l.str(b"; a reply refused errno -").dec(e.unsigned_abs());
            l.str(b", ").dec(now.saturating_sub(at)).str(b" ms ago");
        }
        None => {
            l.str(b"; no reply refused since the request");
        }
    }
    l.end();
}

fn state_word(s: &crate::process::ProcessState) -> &'static [u8] {
    use crate::process::ProcessState as S;
    match s {
        S::New => b"new",
        S::Ready => b"ready",
        S::Running => b"running",
        S::Sleeping => b"sleeping",
        S::Stopped => b"stopped",
        S::Zombie(_) => b"zombie",
        S::Terminated(_) => b"terminated",
    }
}
