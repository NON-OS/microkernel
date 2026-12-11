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

//! `nonos dev grant NAME PHRASE` asks that the app in folder NAME be granted
//! one capability its manifest says it may ask for, in the manifest
//! words. The kernel writes a code to the console, which this window cannot
//! read; `nonos dev confirm CODE`, the code typed back, grants it. A grant is
//! never made from this window alone.

use alloc::string::String;

use nonos_app_skeleton::clients::vfs::read_file;
use nonos_dev::{bits_of, layout, parse, tag_bits, WORDS};
use nonos_libc::{mk_dev_grant_request, DEV_TAG_LEN};

use super::super::fs::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;

/// The largest program a grant is asked for, as the kernel maps one.
const PROGRAM_MAX: u32 = 256 << 20;

pub(super) fn grant(state: &mut State, args: &[&[u8]]) -> bool {
    let Some((name, phrase)) = args.split_first().map(|(n, rest)| (*n, words(rest))) else {
        return say(
            state,
            b"usage: nonos dev grant NAME PHRASE   (as the manifest's may ask for says it)",
        );
    };
    let Ok(name) = core::str::from_utf8(name) else {
        return say(state, b"nonos dev grant: no such app");
    };
    let manifest = match file(state, name, "app.manifest", nonos_dev::MAX_MANIFEST as u32)
        .map(|m| parse(&m))
    {
        Ok(Ok(m)) => m,
        Ok(Err(r)) => {
            let at = if r.line == 0 { String::new() } else { alloc::format!(", line {}", r.line) };
            let line = alloc::format!(
                "nonos dev grant: {name}/app.manifest does not read{at}: {}",
                r.why.says()
            );
            return say(state, line.as_bytes());
        }
        Err(why) => return say(state, why.as_bytes()),
    };
    let Some(unit) = bits_of(&phrase).filter(|u| manifest.optional & u == *u) else {
        let asks: alloc::vec::Vec<&str> =
            WORDS.iter().filter(|(_, b)| manifest.optional & b == *b).map(|(w, _)| *w).collect();
        // A manifest with no `may ask for` line leaves nothing to grant: say
        // so, rather than end the line on an empty list.
        let line = if asks.is_empty() {
            alloc::format!(
                "nonos dev grant: {name} asks for nothing at the console; \
                 add a `may ask for:` line to {name}/app.manifest"
            )
        } else {
            alloc::format!("nonos dev grant: {name} may ask for: {}", asks.join(", "))
        };
        return say(state, line.as_bytes());
    };
    let elf = match file(state, name, &layout::program(name), PROGRAM_MAX) {
        Ok(e) => e,
        Err(why) => {
            return say(state, alloc::format!("{why}; run nonos dev build {name}").as_bytes())
        }
    };
    let tag = match file(state, name, &layout::ceiling_tag(name), DEV_TAG_LEN as u32 + 1)
        .map(<[u8; DEV_TAG_LEN]>::try_from)
    {
        Ok(Ok(t)) => t,
        _ => {
            return say(
                state,
                alloc::format!(
                "nonos dev grant: {name} has no tag from this machine; run nonos dev build {name}"
            )
                .as_bytes(),
            )
        }
    };
    match mk_dev_grant_request(&elf, &tag, tag_bits(&manifest), unit) {
        0 => say(state, b"nonos dev grant: the console shows a code; type nonos dev confirm CODE"),
        -1 => say(
            state,
            b"nonos dev grant: the tag is not this machine's on this build; build it again",
        ),
        -16 => say(
            state,
            b"nonos dev grant: another grant waits at the console, or a wrong code was typed; wait, then ask again",
        ),
        -13 => say(
            state,
            b"nonos dev grant: too many codes went unconfirmed since this machine started; restart it to ask again",
        ),
        e => say(state, alloc::format!("nonos dev grant: refused ({e})").as_bytes()),
    }
}

/// The file `rel` in the app folder `name`, at most `max` bytes.
fn file(state: &mut State, name: &str, rel: &str, max: u32) -> Result<alloc::vec::Vec<u8>, String> {
    let at = abspath(state, alloc::format!("{name}/{rel}").as_bytes());
    let owner = pid(state);
    read_file(owner, &at, max)
        .map_err(|_| alloc::format!("nonos dev grant: {name}/{rel} cannot be read"))
}

/// The words after the name, as one phrase.
fn words(rest: &[&[u8]]) -> String {
    let parts: alloc::vec::Vec<&str> =
        rest.iter().filter_map(|w| core::str::from_utf8(w).ok()).collect();
    parts.join(" ")
}

pub(super) fn say(state: &mut State, line: &[u8]) -> bool {
    Output::new(&mut state.scrollback).writeln(line);
    false
}
