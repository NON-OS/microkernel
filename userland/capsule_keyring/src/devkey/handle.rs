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
//! release keyring has no signing path and answers 60 and 61 as any op it
//! does not know. A publish is refused after its proposal is checked and
//! before anything is signed: it waits for the kernel to ask the person on
//! its own strip (README, Developer key).

use alloc::vec::Vec;

use nonos_devkey::wire::{parse_key, parse_publish, put_index, OP_DEV_KEY, OP_DEV_PUBLISH};
use nonos_libc::mk_time_millis;

use super::audit::line;
use super::callers::terminal_of;
use super::derive::{key_id, keypair};
use super::publish::{publish, Why};
use crate::protocol::{encode_response, Request, EACCES, EINVAL};

fn say(text: &str) {
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(text.as_bytes());
}

pub fn handle(req: Request<'_>, sender: u32) -> Vec<u8> {
    let Some(name) = terminal_of(sender, crate::server::owner_of) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let parsed = match req.op {
        OP_DEV_KEY => parse_key(req.payload).map(|pid| (pid, &[][..])),
        _ => parse_publish(req.payload),
    };
    let Some((pid, proposal)) = parsed else {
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
    match req.op {
        OP_DEV_KEY => {
            say(&line(&id, None, name, sender, "public key given"));
            encode_response(req.seq, 0, &key.public)
        }
        OP_DEV_PUBLISH => {
            let at = mk_time_millis().max(0) as u64;
            let (asked, result) = publish(proposal, &key, super::serial::take(at), at, |_| false);
            let what = asked.as_ref().map(|a| (a.app.as_str(), a.release.as_str(), &a.digest));
            let (status, said) = match &result {
                Ok(_) => (0, "sealed"),
                Err(Why::Consent) => (EACCES, "refused: waits for the kernel consent"),
                Err(Why::Listing(_)) => (EINVAL, "refused: not a listing of this key"),
            };
            say(&line(&id, what, name, sender, said));
            let body = result.ok().and_then(|blob| put_index(&blob)).unwrap_or_default();
            encode_response(req.seq, status, &body)
        }
        _ => encode_response(req.seq, EINVAL, &[]),
    }
}
