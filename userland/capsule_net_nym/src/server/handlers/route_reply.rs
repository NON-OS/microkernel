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

//! `route_reply`: a pushed payload is an ack (by width), a reply fragment under one of
//! the client reply-block keys, or forwarded; whole replies are delivered.

use nonos_libc::mk_uptime_ms;

use crate::reply::{open_reply, reply_message, Collected, Reply, REPLIES};
use crate::sphinx::constants::ACK_PLAINTEXT_SIZE;
use crate::state::TABLE;
use crate::surb::keys_held;
use crate::trace;

/// Take a message the gateway pushed and deliver what it turns out to be.
///
/// Everything here is a filter, and a message that fails any of them is
/// dropped rather than passed on. A gateway pushes whatever it is handed, so
/// arriving is not evidence of anything: only opening under one of the reply
/// block keys the client handed out is. The key names the session the block
/// was built for, and that session alone receives what it opens.
pub fn route_reply(tcp_port: u32, payload: &[u8]) {
    trace::tally::count(trace::tally::Kind::Pushed);
    // An acknowledgement is a fragment id under its own iv and nothing else,
    // so its width names it. It is not a reply and will not open as one. What
    // it says is that the fragment it names arrived, which is the only word
    // the far end sends back unprompted.
    if payload.len() == ACK_PLAINTEXT_SIZE {
        if crate::server::acknowledge(payload) {
            // Sealed under our ack key and carried back: the link works.
            crate::server::link_proven();
            trace::say_num(
                b"fragment acknowledged, still waiting on",
                crate::server::waiting() as u64,
            );
        } else {
            trace::tally::count(trace::tally::Kind::AckAgain);
        }
        return;
    }
    let Some((fragment, owner)) = open_reply(payload) else {
        // Not sealed to one of our blocks: a message another client sealed
        // to the address of this client, or nothing for us at all.
        if !super::route_forward::route_forward(payload) {
            // With no reply block out, nothing can be a reply to us: it is
            // our own loop cover back, which no key opens, as it is built.
            if keys_held() != 0 {
                trace::tally::count(trace::tally::Kind::Unopened);
            } else {
                trace::tally::count(trace::tally::Kind::OwnLoopBack);
                if trace::tally::first_own_loop() {
                    trace::say(b"own loop cover back: no reply block opens it, as built; counted");
                }
            }
        }
        return;
    };
    // Opened under a key we handed out, so the link carries what we seal.
    crate::server::link_proven();
    // It came back on a block of that session, so the far end holds one
    // fewer of its blocks. A session closed since has no blocks to count.
    if TABLE.lock().with_serial(owner, |session| session.surbs.spent()).is_none() {
        trace::say(b"push dropped: the session its reply block was for has closed");
        return;
    }
    let mut pending = REPLIES.lock();
    let message = match pending.collect(owner, &fragment, mk_uptime_ms()) {
        Collected::Complete(message) => message,
        Collected::Held => {
            trace::say_two(
                b"push held: sets waiting, bytes",
                pending.pending() as u64,
                pending.held_bytes() as u64,
            );
            return;
        }
        // The far end resends a fragment whose acknowledgement was slow, so a
        // copy of one already placed or delivered is normal and harmless.
        Collected::Duplicate => {
            trace::say(b"push dropped: a copy of a fragment already taken");
            return;
        }
        Collected::Refused => {
            trace::say_num(
                b"push dropped: not a fragment this will hold, bytes",
                fragment.len() as u64,
            );
            return;
        }
    };
    drop(pending);
    match reply_message(&message) {
        Some(Reply::Data(body)) => {
            trace::say_num(b"reply delivered bytes", body.len() as u64);
            super::deliver::deliver(owner, body);
            super::top_up::send_ahead(tcp_port, owner);
        }
        // The far end has spent down to the reserve it keeps and will say
        // nothing more until it has room to answer. Everything sent after
        // this point depends on the top up going out.
        Some(Reply::SurbRequest { recipient, amount }) => {
            trace::say_num(b"far end asked for reply blocks", amount as u64);
            super::top_up::answer_request(tcp_port, owner, &recipient, amount);
        }
        None => {
            trace::say_num(b"push dropped: not a reply message, bytes", message.len() as u64);
        }
    }
}
