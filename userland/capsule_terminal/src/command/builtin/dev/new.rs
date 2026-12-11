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

//! `nonos dev new NAME LANGUAGE`: a new app in a folder NAME below the
//! current one, from the template of the language, its name written where the
//! template says. The manifest is read as `nonos dev` will read it before
//! anything is written, so a name the manifest refuses writes nothing, and
//! a folder that already exists is left alone.

use nonos_app_skeleton::clients::vfs;
use nonos_dev::{parse, Language};

use super::super::fs::{abspath, pid};
use super::templates::{files, PLACEHOLDER};
use crate::command::output::Output;
use crate::term::state::State;

pub(super) fn new(state: &mut State, args: &[&[u8]]) -> bool {
    let (name, language) = match args {
        [name, lang] => (*name, Language::parse(core::str::from_utf8(lang).unwrap_or(""))),
        _ => return say(state, b"usage: nonos dev new NAME LANGUAGE   (rust, c, go or python)"),
    };
    let Some(language) = language else {
        return say(state, b"nonos dev new: the language is rust, c, go or python");
    };
    let Ok(name) = core::str::from_utf8(name) else {
        return say(state, b"nonos dev new: the name is lower-case letters, digits and -");
    };
    let made = files(language);
    let manifest =
        made.iter().find(|(p, _)| *p == "app.manifest").map(|(_, t)| t.replace(PLACEHOLDER, name));
    if manifest.as_deref().map(|m| parse(m.as_bytes())).is_none_or(|r| r.is_err()) {
        return say(state, b"nonos dev new: the name is 1 to 32 lower-case letters, digits and -");
    }
    let (owner, dir) = (pid(state), abspath(state, name.as_bytes()));
    if vfs::stat(owner, &dir).is_ok() {
        return say(state, b"nonos dev new: that folder already exists; nothing was written");
    }
    for (path, text) in made {
        let at = [&dir[..], b"/", path.as_bytes()].concat();
        if let Err(why) = place(owner, &dir, &at, &text.replace(PLACEHOLDER, name)) {
            return say(state, alloc::format!("nonos dev new: {path}: {why}").as_bytes());
        }
    }
    let line = alloc::format!(
        "nonos dev new: {name}, a {} app, in {name}/; its manifest is {name}/app.manifest",
        language.word()
    );
    Output::new(&mut state.scrollback).writeln(line.as_bytes());
    true
}

/// `text` at `at`, below `dir`, making `dir` and the folders between them.
fn place(owner: u32, dir: &[u8], at: &[u8], text: &str) -> Result<(), &'static str> {
    if vfs::stat(owner, dir).is_err() {
        vfs::mkdir(owner, dir)?;
    }
    let rel = &at[dir.len() + 1..];
    for (i, _) in rel.iter().enumerate().filter(|(_, b)| **b == b'/') {
        let sub = [dir, b"/", &rel[..i]].concat();
        if vfs::stat(owner, &sub).is_err() {
            vfs::mkdir(owner, &sub)?;
        }
    }
    vfs::write_file(owner, at, text.as_bytes())
}

/// One line, then false: what was asked was not done.
fn say(state: &mut State, line: &[u8]) -> bool {
    Output::new(&mut state.scrollback).writeln(line);
    false
}
