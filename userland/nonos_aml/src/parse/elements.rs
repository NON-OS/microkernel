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

//! PackageElementList, section 20.2.5.4: data objects and names, to the end
//! of the package.

use super::parser::Parser;
use super::{Pos, Scopes};
use crate::arena::Imm;
use crate::error::{Error, ErrorKind};
use crate::grammar::Cursor;
use crate::op::Op;

impl<S: Scopes> Parser<'_, S> {
    /// NumElements is not checked against the count here: the grammar lets a
    /// package declare more elements than it initializes, and what to do with
    /// fewer is the rule of the interpreter, not those of the byte grammar.
    ///
    /// `declared` is the NumElements of a Package (u64::MAX for a VarPackage, whose
    /// count is a term). Firmware has shipped a Package whose PkgLength runs
    /// past its last element into the objects after it (HW-T2-001). Once
    /// every declared element is read, an opcode no element may be ends the
    /// package where it starts: the end of the cursor is clamped there, so the
    /// caller goes on from that byte, as ACPICA does. Every element read is
    /// still a whole term under the budget of the parser, and a package that has
    /// not reached its count is refused as before.
    pub(super) fn elements(&mut self, c: &mut Cursor<'_>, declared: u64) -> Result<u32, Error> {
        let (at, mark) = (c.pos, self.arena.mark());
        let mut read = 0u64;
        while !c.done() {
            let (start, saved) = (c.pos, self.arena.checkpoint());
            match self.term(c, Pos::Element) {
                Ok(e) => self.arena.push_kid(e),
                // Refused before anything was built: nothing to undo.
                Err(e)
                    if overrun(&e, start, read, declared) && self.arena.checkpoint() == saved =>
                {
                    c.pos = start;
                    c.end = start;
                    break;
                }
                Err(e) => return Err(e),
            }
            read += 1;
        }
        self.arena.finish(Op::ELEMENTS, at, Imm::None, mark)
    }
}

/// The error the overrun meets of a package: an opcode out of place at the very
/// byte after the declared count of elements.
fn overrun(e: &Error, start: u32, read: u64, declared: u64) -> bool {
    matches!(e.kind, ErrorKind::Misplaced(_)) && e.at == start && read >= declared
}
