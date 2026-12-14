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
//! The two publish ops. DEV_PUBLISH checks the proposal, asks the person on
//! the kernel strip and answers EINPROGRESS with the ticket; DEV_PUBLISH_DONE
//! seals the kept proposal once the kernel answers yes for exactly its digest
//! and nonce; DEV_PUBLISH_WITHDRAW takes an ask back. A receipt kept for
//! the asker (quote.rs) whose hash is anchor 3 of the proposal sets the
//! quote byte of the ask, and follows its answer (kept.rs). The kernel
//! writes the decision record; the line here is a debug echo.

use alloc::format;
use alloc::vec::Vec;

use nonos_dev_listing::{receipt_anchor, summary};
use nonos_devkey::wire::{put_index, EINPROGRESS};
use nonos_ed25519::KeyPair;
use nonos_libc::mk_time_millis;

use super::audit::line;
use super::flow::{ask as flow_ask, done as flow_done, withdraw as flow_withdraw, Done};
use super::publish::publish;
use super::{consent, table};
use crate::protocol::{encode_response, EINVAL};

pub struct Who<'a> {
    pub id: [u8; 32],
    pub name: &'a [u8],
    pub pid: u32,
}

fn say(w: &Who<'_>, asked: Option<(&str, &str, &[u8; 32])>, said: &str) {
    let text = line(&w.id, asked, w.name, w.pid, said);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(text.as_bytes());
}

/// `app` is the name the key was derived from, read from this proposal.
pub fn ask(seq: u32, key: &KeyPair, w: &Who<'_>, proposal: &[u8], app: &[u8]) -> Vec<u8> {
    let sum = summary(proposal, key.public).ok();
    let what = sum.as_ref().map(|(a, r, d)| (a.as_str(), r.as_str(), d));
    let mut seed = [0u8; 32];
    if !crate::entropy::gather_secret(&mut seed) {
        say(w, what, "refused: no seeded entropy for the nonce");
        return encode_response(seq, EINVAL, &[]);
    }
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&seed[..16]);
    crate::wipe::wipe(&mut seed[..]);
    let s = sum.as_ref().map(|(a, r, d)| (a.as_str(), r.as_str(), *d));
    let now = mk_time_millis().max(0) as u64;
    let anchor = receipt_anchor(proposal, key.public).ok();
    let quoted = table::kept(|k| k.matches(w.pid, anchor, now));
    let kernel_ask = |d: &_, n: &_, r, a: &_| consent::ask(d, n, r, a, quoted);
    let got = table::with(|t| flow_ask(t, w.pid, proposal, s, app, nonce, now, kernel_ask));
    match got {
        Ok(ticket) => {
            if quoted {
                table::kept(|k| k.asked(w.pid, ticket, now));
            }
            say(w, what, &format!("asked on the strip, ticket {ticket}"));
            encode_response(seq, EINPROGRESS, &ticket.to_le_bytes())
        }
        Err(e) => {
            say(w, what, &format!("refused: {e}"));
            encode_response(seq, e, &[])
        }
    }
}

pub fn done(seq: u32, key: &KeyPair, w: &Who<'_>, ticket: u64) -> Vec<u8> {
    let at = mk_time_millis().max(0) as u64;
    let seal = |doc: &[u8]| publish(doc, key, super::serial::take(at), at).ok();
    let got = table::with(|t| flow_done(t, w.pid, ticket, consent::apply, seal));
    if table::with(|t| t.find(ticket).is_none()) {
        let sealed = matches!(got, Ok(Done::Sealed(_)));
        table::kept(|k| k.answered(ticket, sealed, at));
    }
    match got {
        Ok(Done::Pending) => encode_response(seq, EINPROGRESS, &ticket.to_le_bytes()),
        Ok(Done::Sealed(blob)) => {
            say(w, None, &format!("ticket {ticket} approved on the strip: sealed"));
            encode_response(seq, 0, &put_index(&blob).unwrap_or_default())
        }
        Err(e) => {
            say(w, None, &format!("ticket {ticket} not sealed: {e}"));
            encode_response(seq, e, &[])
        }
    }
}

/// The asker takes its ask back; the kernel record of the strip says so.
pub fn withdraw(seq: u32, pid: u32, ticket: u64) -> Vec<u8> {
    match table::with(|t| flow_withdraw(t, pid, ticket, consent::withdraw)) {
        Ok(()) => {
            let at = mk_time_millis().max(0) as u64;
            table::kept(|k| k.answered(ticket, false, at));
            encode_response(seq, 0, &[])
        }
        Err(e) => encode_response(seq, e, &[]),
    }
}
