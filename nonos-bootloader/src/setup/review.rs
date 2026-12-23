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

//! The list before a save: every change as what it was and what it becomes.

use super::model::Model;
use crate::display::text::Text;
use crate::display::tui::text::{wrapped, Sink};

pub fn review(out: &mut impl Sink, m: &Model) {
    out.line(b"== kernel setup \xB7 changes ==");
    for c in m.changes() {
        let line = Text::new().push(b"   ").push(c.label).push(b": ");
        out.line(line.push(c.from).push(b" -> ").push(c.to).as_bytes());
    }
    wrapped(out, b"", 0, m.keeping.review());
    out.line(b"enter or f10 save and start \xB7 esc back");
}
