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

//! `nonos dev ask NAME PHRASE`: have the app in folder NAME ask for PHRASE
//! at the console instead of holding it from the start, by rewriting its
//! manifest (nonos_dev::ask). Nothing is granted here; the tags of the
//! last build cover the old manifest, so the line says to build again.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::clients::vfs;
use nonos_dev::{ask as asked, manifest_line, NotAsked, MAX_MANIFEST};

use super::super::fs::{abspath, pid};
use super::grant::say;
use crate::term::state::State;

pub(super) fn ask(state: &mut State, args: &[&[u8]]) -> bool {
    let Some((name, rest)) = args.split_first() else {
        return say(
            state,
            b"usage: nonos dev ask NAME PHRASE   (one of the phrases words.rs lists)",
        );
    };
    let Ok(name) = core::str::from_utf8(name) else {
        return say(state, b"nonos dev ask: no such app");
    };
    let phrase: String = rest
        .iter()
        .filter_map(|w| core::str::from_utf8(w).ok())
        .collect::<alloc::vec::Vec<_>>()
        .join(" ");
    let text = match super::app::file(state, "ask", name, "app.manifest", MAX_MANIFEST as u32) {
        Ok(t) => t,
        Err(line) => return say(state, line.as_bytes()),
    };
    let line = match asked(&text, &phrase) {
        Ok((after, _)) => {
            let at = abspath(state, format!("{name}/app.manifest").as_bytes());
            match vfs::write_file(pid(state), &at, after.as_bytes()) {
                Ok(()) => format!(
                    "nonos dev ask: {name} now asks for {phrase} at the console; \
                     build it again, then nonos dev grant {name} {phrase}"
                ),
                Err(why) => format!("nonos dev ask: {name}/app.manifest: {why}"),
            }
        }
        Err(NotAsked::Manifest(r)) => manifest_line("ask", name, r),
        Err(NotAsked::Unknown) => {
            format!("nonos dev ask: {phrase} is not a phrase a manifest knows")
        }
        Err(NotAsked::Run) => String::from("nonos dev ask: every app needs run from the start"),
        Err(NotAsked::AskedAlready) => format!("nonos dev ask: {name} asks for {phrase} already"),
    };
    say(state, line.as_bytes())
}
