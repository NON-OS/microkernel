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
//! `nonos dev publish NAME [DESCRIPTION]` lists what `nonos dev build` made
//! in the Agora, under Community, as built on this machine: the Terminal
//! makes the proposal (nonos_dev_listing) and the keyring asks the person on
//! the kernel strip (devkey.rs); the wait for that answer is a job
//! (publish_job.rs), which hands the sealed index to the market, with the
//! receipt quoted for this machine written first (publish_quote.rs). The
//! listing waits in the Marketplace window until the person approves the key
//! there.

use alloc::format;
use alloc::string::String;

use nonos_dev_listing::{proposal, proposal_quoted, Built};
use nonos_devkey::Answer;

use super::publish_job::PublishJob;
use super::publish_quote::list;
use crate::command::output::Output;
use crate::term::state::State;

fn say<T>(state: &mut State, line: &str) -> Option<T> {
    Output::new(&mut state.scrollback).writeln(line.as_bytes());
    state.last_status = 1;
    None
}

/// The wait for the person, once the keyring has asked them; None when the
/// line said why not.
pub fn prepare(state: &mut State, args: &[&[u8]]) -> Option<PublishJob> {
    let Some((name, rest)) = args.split_first() else {
        return say(state, "usage: nonos dev publish NAME [DESCRIPTION]");
    };
    let Ok(name) = core::str::from_utf8(name) else {
        return say(state, "nonos dev publish: no such app");
    };
    let description: String = rest
        .iter()
        .filter_map(|w| core::str::from_utf8(w).ok())
        .collect::<alloc::vec::Vec<_>>()
        .join(" ");
    let r = match super::publish_read::read(state, name) {
        Ok(r) => r,
        Err(why) => return say(state, &why),
    };
    let built = Built {
        manifest: &r.manifest,
        manifest_bytes: &r.text,
        program: &r.program,
        recipe: r.recipe,
        tag: &r.tag,
        trailer: &r.trailer,
        root: r.root,
        receipt: &r.receipt,
        publisher_name: "this machine",
        description: &description,
    };
    let key = match super::devkey::public_key(&r.manifest.name) {
        Ok(k) => k,
        Err(super::devkey::ENODEV) => {
            return say(
                state,
                "nonos dev publish: no TPM here; the developer key is bound to a TPM, so nothing is listed",
            )
        }
        Err(_) => {
            return say(
                state,
                "nonos dev publish: no developer key here; a development image holds one",
            )
        }
    };
    let quote = match super::publish_quote::ask(state, &r, name) {
        Ok(q) => q,
        Err(why) => return say(state, &why),
    };
    let doc = match &quote {
        Some((hash, _)) => proposal_quoted(&built, key, *hash),
        None => proposal(&built, key),
    };
    let kept = quote.map(|(_, k)| k);
    let ticket = match super::devkey::ask(&doc) {
        Ok(Answer::Pending(ticket)) => ticket,
        Ok(Answer::Sealed(index)) => {
            let mut out = Output::new(&mut state.scrollback);
            state.last_status = list(&mut out, name, &key, &index, kept.as_ref());
            return None;
        }
        Err(-16) => {
            return say(state, "nonos dev publish: four publishes wait already; try shortly")
        }
        Err(-19) => {
            return say(state, "nonos dev publish: no screen strip to ask on; nothing signed")
        }
        Err(_) => return say(state, "nonos dev publish: the keyring refused the listing"),
    };
    let line = format!(
        "nonos dev publish: approve on the screen strip: Publish {name} to the Agora (Ctrl+C stops)"
    );
    Output::new(&mut state.scrollback).writeln(line.as_bytes());
    Some(PublishJob::new(name, key, ticket, kept))
}
