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

//! Answers the callers of waiting lookups once the serve loop has polled.

use nonos_libc::mk_uptime_ms;

use super::answer::{ask, cancel, read};
use super::lookups::PENDING;
use super::pending::Look;
use super::reach::{outcome, Outcome};
use super::reach_now::note;
use super::unanswered::say_unanswered;
use super::verdict::{failure_errno, Found};
use crate::protocol::dns::{E_OK, E_SERVFAIL, E_TIMEOUT, MAGIC_NDNS, OP_RESOLVE_A};
use crate::server::respond::reply_to;
use crate::state;

/// Answer every waiting lookup whose answer is in, failed on every server,
/// or out of time.
pub fn settle(tx: &mut [u8]) {
    let now = mk_uptime_ms();
    PENDING.lock().sweep(now, |w, expired| {
        let (generation, dns) = (w.query.generation, w.query.dns);
        let found = state::with_dns_link_at(generation, dns, |iface, sockets| {
            if !expired {
                ask(iface, sockets, &mut w.query, now);
            }
            read(sockets, &mut w.query)
        });
        if found == Some(Found::Pending) && !expired {
            return Look::Pending;
        }
        // Whatever ends the lookup, a query still unread on another server is
        // freed, so its slot does not hold an answer no one will read.
        cancel(&mut w.query);
        match found {
            Some(Found::Address(ip)) => {
                note(outcome(&w.query.name[..w.query.name_len], ip));
                let _ = reply_to(w.ipc, (MAGIC_NDNS, OP_RESOLVE_A), E_OK, w.request_id, &ip, tx);
            }
            // A socket set replaced since the lookup started counts as a
            // server that failed it.
            other => {
                let errno = failure_errno(other.unwrap_or(Found::Failed));
                if errno == E_TIMEOUT {
                    say_unanswered(now);
                    note(Outcome::Unanswered);
                } else {
                    note(Outcome::Answered);
                }
                err_to(w.ipc, w.request_id, errno, tx)
            }
        }
        Look::Answered
    });
}

/// End the lookup `pid` gave up waiting on before its new call is served:
/// its slot is freed, and the answer goes by its own id, which the kernel
/// refuses (ETIMEDOUT) as that call gave up, so the new call never gets it.
pub fn settle_for(pid: u32, tx: &mut [u8]) {
    let Some(mut w) = PENDING.lock().take_for(pid) else { return };
    cancel(&mut w.query);
    err_to(w.ipc, w.request_id, E_SERVFAIL, tx);
}

/// A failed lookup's answer, by its own call's id.
fn err_to(ipc: u64, request_id: u32, errno: u16, tx: &mut [u8]) {
    let _ = reply_to(ipc, (MAGIC_NDNS, OP_RESOLVE_A), errno, request_id, &[], tx);
}
