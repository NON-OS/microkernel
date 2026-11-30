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

//! The one source of names the editor reads: what a word at the start of a
//! command can be, what may follow a given command, which paths exist. Tab
//! completion, the completion menu, the colouring of a typed command,
//! "did you mean", `type` and the terminal's in-world discovery all read the
//! same `Catalog`, so no two of them can disagree about what exists.
//!
//! The host decides what it holds. A remote nsh session's catalog has no
//! filesystem and no apps; the local terminal's adds both; the terminal's
//! game wraps either to hide commands not yet earned.

use alloc::vec::Vec;

/// What a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Control flow: `if`, `for`, `done` ...
    Keyword,
    /// A command the shell runs itself.
    Builtin,
    /// A filter: a command that reads the lines a `|` hands it, and only
    /// there.
    Filter,
    /// A name the session's `alias` set.
    Alias,
    /// A command-line tool shipped with the system.
    Tool,
    /// An app on the desktop.
    App,
    /// An app installed from the store.
    Installed,
    /// A flag or value a command takes.
    Argument,
    /// A file.
    File,
    /// A directory.
    Dir,
    /// A shell variable.
    Var,
}

/// One name the catalog offers, with a line saying what it is (empty when
/// the catalog has none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: Vec<u8>,
    pub kind: Kind,
    pub about: Vec<u8>,
}

impl Entry {
    pub fn new(name: &[u8], kind: Kind, about: &[u8]) -> Self {
        Entry { name: name.to_vec(), kind, about: about.to_vec() }
    }
}

pub trait Catalog {
    /// Every name that may start a command.
    fn commands(&self, out: &mut Vec<Entry>);

    /// What `name` is when it starts a command, if anything.
    fn resolve(&self, name: &[u8]) -> Option<Kind> {
        let mut all = Vec::new();
        self.commands(&mut all);
        all.into_iter().find(|e| e.name == name).map(|e| e.kind)
    }

    /// What may follow `command`: its flags, or the names it takes (the
    /// commands `help` explains, the apps `open` opens).
    fn arguments(&self, _command: &[u8], _out: &mut Vec<Entry>) {}

    /// The entries of directory `dir` (empty for the working directory),
    /// as `(name, is_dir)`. False when this host has no files to list.
    fn list_dir(&self, _dir: &[u8], _out: &mut Vec<(Vec<u8>, bool)>) -> bool {
        false
    }

    /// Whether `path` exists; None when this host cannot tell.
    fn exists(&self, _path: &[u8]) -> Option<bool> {
        None
    }

    /// The names of the variables set.
    fn vars(&self, _out: &mut Vec<Vec<u8>>) {}
}

/// How well a candidate matches what was typed. Lower is better; a
/// completion offers only the best tier any candidate reaches, so typing
/// `cal` offers `calc` before it would ever offer `local`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    Prefix,
    PrefixAnyCase,
    Within,
}

/// How `name` fits `typed`, if it does at all.
pub fn fit(name: &[u8], typed: &[u8]) -> Option<Fit> {
    if name.starts_with(typed) {
        return Some(Fit::Prefix);
    }
    if name.len() >= typed.len() && name[..typed.len()].eq_ignore_ascii_case(typed) {
        return Some(Fit::PrefixAnyCase);
    }
    if typed.len() >= 2 && name.windows(typed.len()).any(|w| w.eq_ignore_ascii_case(typed)) {
        return Some(Fit::Within);
    }
    None
}

/// The entries that fit `typed` best, sorted by name, without repeats.
pub fn best(entries: Vec<Entry>, typed: &[u8]) -> Vec<Entry> {
    let mut scored: Vec<(Fit, Entry)> =
        entries.into_iter().filter_map(|e| fit(&e.name, typed).map(|f| (f, e))).collect();
    let Some(top) = scored.iter().map(|(f, _)| *f).min() else {
        return Vec::new();
    };
    scored.retain(|(f, _)| *f == top);
    let mut out: Vec<Entry> = scored.into_iter().map(|(_, e)| e).collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(&b.kind)));
    out.dedup_by(|a, b| a.name == b.name);
    out
}
