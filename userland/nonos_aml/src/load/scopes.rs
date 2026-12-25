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

//! The parser's view of the namespace: where it stands, and how many
//! arguments a name it meets takes.

use super::scope_path::joined;
use crate::grammar::NamePath;
use crate::namespace::{absolute, Id, Namespace, Seg};
use crate::parse::Scopes;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// Tracks the parser's scope as an absolute path, which need not exist in
/// the namespace yet: a table is parsed before its objects are added. Methods
/// the table declares as it goes are remembered beside the namespace, so a
/// load-time call to one defined earlier in the same table is read with its
/// arguments. Each is kept under its scope's number and its own NameSeg: a
/// scope's path is kept once, numbered when the first object is declared in
/// it, so a declaration copies and compares no path.
pub struct ParseScopes<'n> {
    pub(super) ns: &'n Namespace,
    path: Vec<Seg>,
    /// The number of `path`, once something was declared in it.
    here: Option<u32>,
    saved: Vec<(Vec<Seg>, Option<u32>)>,
    pub(super) scopes: BTreeMap<Vec<Seg>, u32>,
    /// Each declared method's arguments, under `declared_key`.
    pub(super) declared: BTreeMap<u64, u8>,
}

/// The key of `seg` declared in the scope numbered `scope`: one to one, and
/// never walked in order, so the packing's order does not matter.
pub(super) fn declared_key(scope: u32, seg: Seg) -> u64 {
    u64::from(scope) << 32 | u64::from(u32::from_le_bytes(seg))
}

impl<'n> ParseScopes<'n> {
    /// Stands in `scope`: the root for a table, a method for its body.
    pub fn new(ns: &'n Namespace, scope: Id) -> Self {
        let (path, saved) = (absolute(ns, scope), Vec::new());
        Self { ns, path, here: None, saved, scopes: BTreeMap::new(), declared: BTreeMap::new() }
    }
}

/// The number of the scope at `path`, given it now if it has none.
fn number(scopes: &mut BTreeMap<Vec<Seg>, u32>, path: &[Seg]) -> u32 {
    if let Some(&n) = scopes.get(path) {
        return n;
    }
    let n = scopes.len() as u32;
    scopes.insert(path.to_vec(), n);
    n
}

impl Scopes for ParseScopes<'_> {
    fn enter(&mut self, bytes: &[u8], name: NamePath) {
        let next = joined(&self.path, bytes, name);
        let was = (core::mem::replace(&mut self.path, next), self.here.take());
        self.saved.push(was);
    }
    fn leave(&mut self) {
        if let Some((p, here)) = self.saved.pop() {
            (self.path, self.here) = (p, here);
        }
    }
    fn declare(&mut self, bytes: &[u8], name: NamePath, args: u8) {
        if !name.root && name.up == 0 && name.count == 1 {
            let here = match self.here {
                Some(n) => n,
                None => *self.here.insert(number(&mut self.scopes, &self.path)),
            };
            self.declared.insert(declared_key(here, name.seg(bytes, 0)), args);
            return;
        }
        let full = joined(&self.path, bytes, name);
        let Some((last, scope)) = full.split_last() else { return };
        let n = number(&mut self.scopes, scope);
        self.declared.insert(declared_key(n, *last), args);
    }
    /// Section 5.3's search rules for a lone NameSeg, the exact path for
    /// anything else.
    fn arity(&self, bytes: &[u8], name: NamePath) -> u8 {
        if name.root || name.up > 0 || name.count != 1 {
            return self.lookup(&joined(&self.path, bytes, name)).unwrap_or(0);
        }
        // One buffer for every depth: the scope cut to it, then the name.
        let seg = name.seg(bytes, 0);
        let mut at = Vec::with_capacity(self.path.len() + 1);
        at.extend_from_slice(&self.path);
        for depth in (0..=self.path.len()).rev() {
            at.truncate(depth);
            at.push(seg);
            if let Some(args) = self.lookup(&at) {
                return args;
            }
        }
        0
    }
}
