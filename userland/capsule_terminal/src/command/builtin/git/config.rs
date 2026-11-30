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
//! `git config [--global] <section.key> [<value>]`: read or set one value
//! in the repository's config, or with `--global` in `$HOME/.gitconfig`.

extern crate alloc;

use alloc::format;
use alloc::string::String;

use nonos_git::{config_get, config_set, ConfigSetError, Storage};

use crate::command::output::Output;
use crate::term::state::State;

use super::identity::{global_path, root_storage};
use super::repo::{storage, GIT_DIR};

pub(super) fn run(state: &mut State, argv: &[&[u8]]) {
    let (global, rest) = match argv {
        [b"--global", rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    let (key, value) = match rest {
        [key] => (*key, None),
        [key, value] => (*key, Some(*value)),
        _ => return say(state, "usage: git config [--global] <section.key> [<value>]"),
    };
    let Ok(key) = core::str::from_utf8(key) else {
        return say(state, "error: invalid key");
    };
    let Some((section, name)) = split_key(key) else {
        let text = format!("error: invalid key: {key}");
        return say(state, &text);
    };
    let value = match value.map(core::str::from_utf8) {
        None => None,
        Some(Ok(v)) => Some(v),
        Some(Err(_)) => return say(state, "error: a value must be UTF-8"),
    };
    // The file: a path in a storage, with the storage chosen by scope.
    let (mut store, path) = if global {
        let Some(path) = global_path(state) else {
            return say(state, "fatal: $HOME not set");
        };
        (root_storage(state), path)
    } else {
        let repo = storage(state);
        if !repo.is_dir(GIT_DIR) {
            return say(state, "fatal: not in a git directory");
        }
        (repo, format!("{GIT_DIR}/config"))
    };
    let text = match store.read(&path) {
        Ok(raw) => match String::from_utf8(raw) {
            Ok(t) => t,
            Err(_) => return say(state, &format!("fatal: bad config line 1 in file {path}")),
        },
        Err(_) => String::new(),
    };
    match value {
        None => match config_get(&text, section, name) {
            Ok(Some(entry)) => {
                let shown = entry.value.unwrap_or_default();
                for line in shown.split('\n') {
                    Output::new(&mut state.scrollback).writeln(line.as_bytes());
                }
            }
            // Unset prints nothing, as git does (it exits 1).
            Ok(None) => {}
            Err(e) => say(state, &format!("fatal: bad config line {} in file {path}", e.line)),
        },
        Some(v) => match config_set(&text, section, name, v) {
            Ok(new) => {
                if store.write(&path, new.as_bytes()).is_err() {
                    say(state, &format!("error: could not write config file {path}"));
                }
            }
            Err(ConfigSetError::Syntax(e)) => {
                say(state, &format!("fatal: bad config line {} in file {path}", e.line))
            }
            Err(ConfigSetError::MultipleValues) => {
                say(state, &format!("warning: {key} has multiple values"));
                say(state, "error: cannot overwrite multiple values with a single value");
            }
            Err(ConfigSetError::Nul) => say(state, "error: a value cannot hold a NUL byte"),
        },
    }
}

/// `section.key` as git names a variable with no subsection: a section of
/// letters, digits, `-` and `.`-free; a key starting with a letter, then
/// letters, digits and `-`.
fn split_key(key: &str) -> Option<(&str, &str)> {
    let (section, name) = key.split_once('.')?;
    let ok_section =
        !section.is_empty() && section.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let ok_name = name.bytes().next().is_some_and(|b| b.is_ascii_alphabetic())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    (ok_section && ok_name).then_some((section, name))
}

fn say(state: &mut State, text: &str) {
    Output::new(&mut state.scrollback).writeln(text.as_bytes());
}
