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
//! makes the proposal (nonos_dev_listing), the keyring seals it with the
//! developer key once the person says yes (devkey.rs), and the market keeps
//! it (OP_PUBLISH_LOCAL). The listing waits in the Marketplace window until
//! the person approves the key there.

use alloc::format;
use alloc::string::String;

use nonos_dev_listing::{key_id, proposal, Built, APP_PREFIX};
use nonos_market_proto::OP_PUBLISH_LOCAL;

use super::super::market::call as market;
use crate::command::output::Output;
use crate::term::state::State;

fn say(state: &mut State, line: &str) -> bool {
    Output::new(&mut state.scrollback).writeln(line.as_bytes());
    false
}

pub(super) fn publish(state: &mut State, args: &[&[u8]]) -> bool {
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
        package_path: &r.path,
        publisher_name: "this machine",
        description: &description,
    };
    let key = match super::devkey::public_key() {
        Ok(k) => k,
        Err(_) => {
            return say(
                state,
                "nonos dev publish: no developer key here; a development image holds one",
            )
        }
    };
    let index = match super::devkey::seal(&proposal(&built, key)) {
        Ok(blob) => blob,
        Err(-13) => {
            return say(
                state,
                &format!("nonos dev publish: not approved; nothing of {name} was signed"),
            )
        }
        Err(_) => return say(state, "nonos dev publish: the keyring refused the listing"),
    };
    match market(OP_PUBLISH_LOCAL, &index) {
        Ok(_) => {
            let id: String = key_id(&key)[..8].iter().map(|b| format!("{b:02x}")).collect();
            let line = format!(
                "published {APP_PREFIX}{name} under Community, key {id}...; \
                 approve the key in the Marketplace window to install it"
            );
            say(state, &line);
            true
        }
        Err(why) => {
            why.say(&mut Output::new(&mut state.scrollback), "the market keeps no such listing");
            false
        }
    }
}
