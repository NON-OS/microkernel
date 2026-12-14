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

//! `nonos dev import NAME`: the listing of an app published on another
//! machine, handed to the market here. The app folder NAME in the current
//! folder holds what that machine wrote under out/: the program, its
//! trailer, the quoted receipt and the sealed index (publish_quote.rs). The
//! market keeps the index as it keeps one published here: unready until
//! the person trusts its key, and never counted as signed by the operator
//! (capsule_market, ingest/load/local.rs).

use alloc::format;

use nonos_dev::layout;
use nonos_market_proto::OP_PUBLISH_LOCAL;
use nonos_terminal_start::valid;

use super::super::market::call as market;
use crate::command::output::Output;
use crate::term::state::State;

/// The most a sealed one-entry index takes.
const LISTING_MAX: u32 = 32 << 10;

pub fn import(state: &mut State, args: &[&[u8]]) -> bool {
    let name = match args {
        [name] if valid(name) => core::str::from_utf8(name).unwrap_or(""),
        _ => return super::grant::say(state, b"usage: nonos dev import NAME"),
    };
    let index = match super::app::file(state, "import", name, &layout::listing(name), LISTING_MAX) {
        Ok(index) => index,
        Err(line) => return super::grant::say(state, line.as_bytes()),
    };
    let mut out = Output::new(&mut state.scrollback);
    match market(OP_PUBLISH_LOCAL, &index) {
        Ok(_) => {
            let line = format!(
                "nonos dev import: community.{name} is listed; approve its key in the \
                 Marketplace window"
            );
            out.writeln(line.as_bytes());
            true
        }
        Err(why) => {
            why.say(&mut out, "the market keeps no such listing");
            false
        }
    }
}
