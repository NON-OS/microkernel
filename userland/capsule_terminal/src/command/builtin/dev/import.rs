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
//! (capsule_market, ingest/load/local.rs). The listing and the three files
//! are checked first, as a start of the app checks them (imported.rs), so a
//! wrong or damaged copy is refused here, not found later in the window.

use alloc::format;

use nonos_dev::layout;
use nonos_market_proto::{ReplyError, OP_PUBLISH_LOCAL};
use nonos_terminal_start::valid;

use super::super::fs::{abspath, pid};
use super::super::market::call as market;
use super::super::market::Failure;
use super::imported::{checked, LISTING_MAX};
use super::publish_said::{said, HELD_THIS_BOOT};
use crate::command::output::Output;
use crate::term::state::State;

pub fn import(state: &mut State, args: &[&[u8]]) -> bool {
    let name = match args {
        [name] if valid(name) => core::str::from_utf8(name).unwrap_or(""),
        _ => return super::grant::say(state, b"usage: nonos dev import NAME"),
    };
    let index = match super::app::file(state, "import", name, &layout::listing(name), LISTING_MAX) {
        Ok(index) => index,
        Err(line) => return super::grant::say(state, line.as_bytes()),
    };
    let (owner, dir) = (pid(state), abspath(state, name.as_bytes()));
    if let Err(why) = checked(owner, &dir, name) {
        return super::grant::say(state, format!("nonos dev import: {why}").as_bytes());
    }
    let mut out = Output::new(&mut state.scrollback);
    let kept = match market(OP_PUBLISH_LOCAL, &index) {
        Ok(_) => true,
        Err(Failure::Reply(ReplyError::Status(HELD_THIS_BOOT))) => false,
        Err(why) => {
            why.say(&mut out, "the market keeps no such listing");
            return false;
        }
    };
    let line = format!(
        "nonos dev import: community.{name} is listed; approve its key in the Marketplace window"
    );
    out.writeln(said(&line, kept).as_bytes());
    true
}
