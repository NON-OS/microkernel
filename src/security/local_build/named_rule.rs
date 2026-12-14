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

//! The named start of a tool image (ADR 0006, decision 4 of the go page,
//! C1 of the go run page): a child from an image the kernel carries, asked
//! by its name with no image bytes. One order: the start rule for the tool
//! form, EPERM; the form word (named_word.rs), EINVAL; the name in the pack
//! of the tree of the caller alone (named_pack.rs), ENOENT. Until unit 8
//! grants the route every caller is EPERM, as the tool form is
//! (proc_spawn/tool.rs). Pure; starts nothing.

use super::named_pack::{image_in, Image, Pack};
use super::named_word::{well_formed, Word};
use super::start_rule::{admits, Form, StartedBy};
use super::tool_trees::ToolTree;

/// Whether unit 8 has granted the route; until then every caller is EPERM.
pub const GRANTED: bool = false;

/// The route a named start is asked on. Its field is private: outside the
/// test build the one route is `ROUTE`, granted as `GRANTED` says, so no
/// call site can ask the rule as if unit 8 had granted it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Route {
    granted: bool,
}

/// The route of this kernel.
pub const ROUTE: Route = Route { granted: GRANTED };

/// A granted route, so the host tests run the order the rule keeps once
/// unit 8 grants it. Only a test build holds it, never the kernel.
#[cfg(test)]
pub const GRANTED_ROUTE: Route = Route { granted: true };

/// The caller, as the start rule is asked about it, and the tool tree of
/// its signed namespace, None for a process that is no tool.
#[derive(Clone, Copy, Debug)]
pub struct Caller<'t> {
    pub rooted: bool,
    pub tool: bool,
    pub started_by: Option<StartedBy>,
    pub caps: u64,
    pub tree: Option<&'t ToolTree>,
}

/// A named start the rule refuses, by its Linux errno
/// (syscall/microkernel/errnos.rs): `Refusal::Inval as i64` is -22.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i64)]
pub enum Refusal {
    Perm = -1,
    NoEnt = -2,
    Inval = -22,
}

/// The image a named start would take, or its refusal.
pub type Answer<'p> = Result<&'p Image, Refusal>;

/// The two refusals before the name is read: EPERM, then EINVAL. A call
/// site reads the `elf_len` bytes of the name only once this is Ok.
pub fn gate<'c>(route: Route, c: &Caller<'c>, w: Word) -> Result<&'c ToolTree, Refusal> {
    let admitted = admits(Form::Tool, c.rooted, c.tool, c.started_by, c.caps).is_ok();
    let Some(tree) = c.tree.filter(|_| route.granted && admitted) else {
        return Err(Refusal::Perm);
    };
    if !well_formed(w) {
        return Err(Refusal::Inval);
    }
    Ok(tree)
}

/// The answer of this kernel: EPERM to every caller until unit 8 grants it.
pub fn named<'p>(c: &Caller, w: Word, name: &[u8], packs: &'p [Pack]) -> Answer<'p> {
    decide(ROUTE, c, w, name, packs)
}

/// The rule in its order, on `route`; a name of another length than the
/// word gives is EINVAL.
pub fn decide<'p>(route: Route, c: &Caller, w: Word, name: &[u8], p: &'p [Pack]) -> Answer<'p> {
    let tree = gate(route, c, w)?;
    if name.len() != w.elf_len as usize {
        return Err(Refusal::Inval);
    }
    image_in(p, tree, name).ok_or(Refusal::NoEnt)
}
