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
//! The two ops, framed as nonos_devkey says. A Terminal alone may ask. The
//! module is built only with the dev-publish feature (main.rs), so a
//! release keyring has no signing path and answers 60, 61 and 62 as any op
//! it does not know. A publish is sealed only once the kernel has asked the
//! person on its own strip and they approved (handle_publish.rs).

use alloc::vec::Vec;

use nonos_devkey::wire::{parse_done, parse_key, parse_publish, OP_DEV_KEY, OP_DEV_PUBLISH};

use super::audit::line;
use super::callers::terminal_of;
use super::derive::{key_id, keypair};
use super::handle_publish::{ask, done, Who};
use crate::protocol::{encode_response, Request, EACCES, EINVAL};

enum Body<'a> {
    Key,
    Proposal(&'a [u8]),
    Ticket(u64),
}

fn say(text: &str) {
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(text.as_bytes());
}

pub fn handle(req: Request<'_>, sender: u32) -> Vec<u8> {
    let Some(name) = terminal_of(sender, crate::server::owner_of) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let parsed = match req.op {
        OP_DEV_KEY => parse_key(req.payload).map(|pid| (pid, Body::Key)),
        OP_DEV_PUBLISH => parse_publish(req.payload).map(|(pid, p)| (pid, Body::Proposal(p))),
        _ => parse_done(req.payload).map(|(pid, t)| (pid, Body::Ticket(t))),
    };
    let Some((pid, body)) = parsed else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    if crate::server::resolve_caller(pid, sender).is_none() {
        return encode_response(req.seq, EACCES, &[]);
    }
    let Ok(mut root) = crate::vault::root::machine_root() else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let key = keypair(&root);
    crate::wipe::wipe(&mut root);
    let id = key_id(&key.public);
    let who = Who { id, name, pid: sender };
    match body {
        Body::Key => {
            say(&line(&id, None, name, sender, "public key given"));
            encode_response(req.seq, 0, &key.public)
        }
        Body::Proposal(proposal) => ask(req.seq, &key, &who, proposal),
        Body::Ticket(ticket) => done(req.seq, &key, &who, ticket),
    }
}
