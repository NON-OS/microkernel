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

//! Sending again what the far end has not acknowledged.
//!
//! See `ack/ledger.rs` for why: a message reaches an exit only whole, and a
//! request carrying its reply blocks is a dozen packets or more. Every packet
//! that leaves for a recipient is recorded here, every acknowledgement that
//! comes home takes its fragment off, and on each turn of the loop whatever
//! has waited past its time is sealed again on a fresh route and sent.

use alloc::vec::Vec;
use nonos_libc::mk_uptime_ms;
use spin::Mutex;

use crate::ack::ledger::{Ledger, Resend, LEDGER_RECIPIENT};
use crate::ack::open_ack;
use crate::mixnet::Encoded;
use crate::state::{ack_key, Session, TABLE};
use crate::trace;

/// What is due for one recipient, sealed again, and its sending.
#[path = "resend_build.rs"]
mod build;
use build::{build, send};

pub(super) static LEDGER: Mutex<Ledger> = Mutex::new(Ledger::new());

/// Who the messages of a session are for: identity, encryption key, gateway.
pub fn recipient_of(session: &Session) -> [u8; LEDGER_RECIPIENT] {
    session.recipient()
}

/// Record fragments that have just gone out to `recipient` for the first
/// time.
pub fn record(recipient: &[u8; LEDGER_RECIPIENT], sent: Vec<Encoded>) {
    let now = mk_uptime_ms();
    let mut ledger = LEDGER.lock();
    let mut evicted = 0;
    for e in sent {
        evicted += ledger.sent(e.frag_id, *recipient, e.fragment, now, e.wait_ms, 1);
    }
    if evicted != 0 {
        trace::say_two(
            b"resend: ledger full, let go, bytes held",
            evicted as u64,
            ledger.bytes() as u64,
        );
    }
}

/// An acknowledgement came home. Returns whether it named a fragment still
/// waiting on one.
pub fn acknowledge(payload: &[u8]) -> bool {
    let Some(key) = ack_key() else {
        return false;
    };
    let Some(id) = open_ack(&key, payload) else {
        return false;
    };
    LEDGER.lock().acked(&id)
}

/// Fragments still waiting on an acknowledgement.
pub fn waiting() -> usize {
    LEDGER.lock().len()
}

/// Send again whatever has waited past its time.
pub fn resend_tick() {
    let now = mk_uptime_ms();
    {
        let ledger = LEDGER.lock();
        if ledger.is_empty() || ledger.next_due().is_some_and(|due| due > now) {
            return;
        }
    }
    let mut table = TABLE.lock();
    // Any number of sessions are bound, each to its own recipient or a shared
    // one. A fragment for a recipient no session is bound to any more is let
    // go: nobody is talking to it. The rest are resent by a session bound to
    // their recipient.
    let live = table.recipients();
    let swept = LEDGER.lock().due(now, &live, None, &mut Vec::new());
    if swept.stale != 0 {
        trace::say_num(b"resend: recipient no longer bound, fragments let go", swept.stale as u64);
    }
    let mut built = Vec::new();
    for recipient in live.iter() {
        built.extend(table.with_recipient(recipient, |s| build(s, now, &live)).flatten());
    }
    drop(table);
    for (_via, recipient, packets) in built {
        send(&recipient, packets);
    }
}

/// A resent fragment has left: it waits on its acknowledgement again.
pub fn resent(recipient: &[u8; LEDGER_RECIPIENT], resend: Resend, wait_ms: i64) {
    let sends = resend.sends.saturating_add(1);
    LEDGER.lock().sent(resend.frag_id, *recipient, resend.fragment, mk_uptime_ms(), wait_ms, sends);
}
