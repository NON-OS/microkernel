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
//! The developer key ops, framed as nonos_devkey says. A Terminal alone may
//! ask. The module is built only with the dev-publish feature (main.rs), so
//! a release keyring has no signing path and answers 60 to 65 as any op it
//! does not know. A publish is sealed only once the kernel has asked the
//! person on its own strip and they approved (handle_publish.rs).

use alloc::vec::Vec;

use nonos_devkey::quote_wire::{parse_quote, parse_quoted, Quote};
use nonos_devkey::wire::{
    app_named, parse_done, parse_key, parse_publish, OP_DEV_KEY, OP_DEV_PUBLISH,
    OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW, OP_DEV_QUOTE,
};

use super::audit::line;
use super::callers::terminal_of;
use super::derive::{key_id, keypair, no_tpm};
use super::handle_publish::{ask, done, withdraw, Who};
use super::quote::{quote, taken};
use super::table;
use crate::protocol::{encode_response, Request, EACCES, EINVAL, ENODEV};

const ENOENT: i32 = -2;

enum Body<'a> {
    Key(&'a [u8]),
    Proposal(&'a [u8]),
    Ticket(u64),
    Withdraw(u64),
    Quote(Quote<'a>),
    Quoted,
}

/// The app whose key the request is for: named in a key request, named in
/// the proposal itself, or kept with the ask of a ticket.
fn app_of(body: &Body<'_>) -> Result<Vec<u8>, i32> {
    match body {
        Body::Key(app) => Ok(app.to_vec()),
        Body::Quote(q) => Ok(q.app.to_vec()),
        Body::Proposal(p) if p.len() <= nonos_dev_listing::PROPOSAL_MAX => {
            let e = nonos_marketplace_abi::decode_entry_document(p).map_err(|_| EINVAL)?;
            let app = e.name.into_bytes();
            app_named(&app).then_some(app).ok_or(EINVAL)
        }
        Body::Proposal(_) => Err(EINVAL),
        Body::Ticket(t) | Body::Withdraw(t) => {
            table::with(|tb| tb.find(*t).map(|e| e.app.clone())).ok_or(ENOENT)
        }
        Body::Quoted => Err(EINVAL),
    }
}

fn say(text: &str) {
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(text.as_bytes());
}

pub fn handle(req: Request<'_>, sender: u32) -> Vec<u8> {
    let Some(name) = terminal_of(sender, crate::server::owner_of) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let parsed = match req.op {
        OP_DEV_KEY => parse_key(req.payload).map(|(pid, app)| (pid, Body::Key(app))),
        OP_DEV_PUBLISH => parse_publish(req.payload).map(|(pid, p)| (pid, Body::Proposal(p))),
        OP_DEV_PUBLISH_DONE => parse_done(req.payload).map(|(pid, t)| (pid, Body::Ticket(t))),
        OP_DEV_PUBLISH_WITHDRAW => parse_done(req.payload).map(|(pid, t)| (pid, Body::Withdraw(t))),
        OP_DEV_QUOTE => parse_quote(req.payload).map(|(pid, q)| (pid, Body::Quote(q))),
        _ => parse_quoted(req.payload).map(|pid| (pid, Body::Quoted)),
    };
    let Some((pid, body)) = parsed else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    if crate::server::resolve_caller(pid, sender).is_none() {
        return encode_response(req.seq, EACCES, &[]);
    }
    match body {
        Body::Withdraw(ticket) => return withdraw(req.seq, sender, ticket),
        Body::Quoted => return taken(req.seq, sender),
        _ => {}
    }
    let app = match app_of(&body) {
        Ok(app) => app,
        Err(e) => return encode_response(req.seq, e, &[]),
    };
    let mut root = match crate::vault::root::machine_root() {
        Ok(root) => root,
        Err(e) if no_tpm(e) => return encode_response(req.seq, ENODEV, &[]),
        Err(_) => return encode_response(req.seq, EINVAL, &[]),
    };
    let key = keypair(&root, &app);
    crate::wipe::wipe(&mut root);
    let id = key_id(&key.public);
    let who = Who { id, name, pid: sender };
    match body {
        Body::Key(_) => {
            say(&line(&id, None, name, sender, "public key given"));
            encode_response(req.seq, 0, &key.public)
        }
        Body::Proposal(proposal) => ask(req.seq, &key, &who, proposal, &app),
        Body::Ticket(ticket) => done(req.seq, &key, &who, ticket),
        Body::Quote(q) => quote(req.seq, &key, &who, &q),
        Body::Withdraw(_) | Body::Quoted => encode_response(req.seq, EINVAL, &[]),
    }
}
