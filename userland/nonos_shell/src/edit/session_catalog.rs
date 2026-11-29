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

//! The catalog of a headless session: the names `Session` runs, the
//! filters after `|`, the control-flow words, and the session's own aliases
//! and variables, each command with the summary its help page gives and
//! its flags with what each does. It
//! lists no files and no apps: a headless session holds neither.

use super::catalog::{Catalog, Entry, Kind};
use crate::session::pages::{flags, summary};
use crate::session::{Session, CONTROL, FILTERS, NAMES};
use alloc::vec::Vec;

pub struct SessionCatalog<'a>(pub &'a Session);

impl Catalog for SessionCatalog<'_> {
    fn commands(&self, out: &mut Vec<Entry>) {
        out.extend(NAMES.iter().map(|n| Entry::new(n, Kind::Builtin, summary(n))));
        out.extend(FILTERS.iter().map(|n| Entry::new(n, Kind::Filter, summary(n))));
        let words = CONTROL.iter().filter(|n| **n != b"in");
        out.extend(words.map(|n| Entry::new(n, Kind::Keyword, summary(n))));
        out.extend(self.0.aliases.iter().map(|(n, _)| Entry::new(n, Kind::Alias, b"")));
    }

    fn resolve(&self, name: &[u8]) -> Option<Kind> {
        if self.0.aliases.iter().any(|(n, _)| n == name) {
            return Some(Kind::Alias);
        }
        if NAMES.contains(&name) {
            return Some(Kind::Builtin);
        }
        if FILTERS.contains(&name) {
            return Some(Kind::Filter);
        }
        CONTROL.contains(&name).then_some(Kind::Keyword)
    }

    fn arguments(&self, command: &[u8], out: &mut Vec<Entry>) {
        out.extend(flags(command).iter().map(|(f, about)| Entry::new(f, Kind::Argument, about)));
        if matches!(command, b"help" | b"man" | b"type" | b"which") {
            out.extend(
                NAMES
                    .iter()
                    .chain(FILTERS)
                    .chain(CONTROL)
                    .map(|n| Entry::new(n, Kind::Argument, summary(n))),
            );
        }
    }

    fn vars(&self, out: &mut Vec<Vec<u8>>) {
        out.extend(self.0.vars.iter().map(|(n, _)| n.clone()));
    }
}
