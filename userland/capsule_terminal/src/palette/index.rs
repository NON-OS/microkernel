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

use super::actions::ACTIONS;
use super::entry::{Action, Entry, Kind};
use super::index_src::HISTORY_MAX;
use super::verbs::VERBS;
use crate::term::prefs::types::{Project, MAX_PROJECTS};
use crate::term::state::State;
use crate::term::terminal::MAX_TABS;

/// Rows the index can hold: every verb, a slice of history, every session
/// and project, and the actions. Fixed so building an index costs no
/// allocation on the query path.
pub const CAP: usize = 48;

// Every row the index can be asked for has room, so none is dropped.
const _: () = assert!(VERBS.len() + HISTORY_MAX + MAX_TABS + MAX_PROJECTS + ACTIONS.len() <= CAP);

pub struct Index<'a> {
    items: [Entry<'a>; CAP],
    len: usize,
}

impl<'a> Index<'a> {
    pub fn build(tabs: &'a [State], active: usize, projects: &'a [Project]) -> Self {
        let mut ix = Self { items: [Entry::default(); CAP], len: 0 };
        for (verb, hint) in VERBS.iter() {
            ix.push(Kind::Command, verb, hint, Action::Run);
        }
        if let Some(s) = tabs.get(active) {
            ix.history(s);
        }
        ix.sessions(tabs);
        for (i, p) in projects.iter().enumerate() {
            ix.push(Kind::Project, p.as_str(), "enter", Action::Project(i as u16));
        }
        for (label, hint, action) in ACTIONS {
            ix.push(Kind::Action, label, hint, action);
        }
        ix
    }

    pub(super) fn push(&mut self, kind: Kind, label: &'a str, hint: &'a str, action: Action) {
        if self.len < CAP && !label.is_empty() {
            self.items[self.len] = Entry { kind, label, hint, action };
            self.len += 1;
        }
    }

    pub fn slice(&self) -> &[Entry<'a>] {
        &self.items[..self.len]
    }
}
