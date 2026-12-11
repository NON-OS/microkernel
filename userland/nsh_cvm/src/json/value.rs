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

//! A strict JSON reader (RFC 8259) for signed vendor collateral: objects,
//! arrays, strings without escapes, non-negative integers, true, false and
//! null. A name given twice in one object, nesting deeper than `MAX_DEPTH`,
//! a document over `MAX_DOC`, and anything trailing are refused, so one
//! document can be read only one way.

use super::node::{Node, Value};
use super::read::Reader;

/// The largest document read: Intel TCB Info is under 8 KiB.
pub const MAX_DOC: usize = 65_536;
/// The deepest nesting read: TCB Info nests six levels.
pub const MAX_DEPTH: usize = 12;

impl<'a> Reader<'a> {
    fn node(&mut self, depth: usize) -> Option<Node<'a>> {
        self.blank();
        let start = self.at;
        let value = match *self.b.get(self.at)? {
            b'{' if depth < MAX_DEPTH => {
                self.at += 1;
                let members = self.list(b'}', |r| {
                    let k = r.string()?;
                    r.eat(b':')?;
                    Some((k, r.node(depth + 1)?))
                })?;
                let twice = members
                    .iter()
                    .enumerate()
                    .any(|(i, (k, _))| members[..i].iter().any(|(o, _)| o == k));
                (!twice).then_some(Value::Object(members))?
            }
            b'[' if depth < MAX_DEPTH => {
                self.at += 1;
                Value::Array(self.list(b']', |r| r.node(depth + 1))?)
            }
            b'"' => Value::Str(self.string()?),
            b't' => self.word(b"true").map(|_| Value::Bool(true))?,
            b'f' => self.word(b"false").map(|_| Value::Bool(false))?,
            b'n' => self.word(b"null").map(|_| Value::Null)?,
            b'0'..=b'9' => Value::Int(self.int()?),
            _ => return None,
        };
        Some(Node { value, raw: &self.b[start..self.at] })
    }
}

/// The document in `b`, which must be one value and nothing after it.
pub fn parse(b: &[u8]) -> Option<Node<'_>> {
    if b.len() > MAX_DOC {
        return None;
    }
    let mut r = Reader { b, at: 0 };
    let node = r.node(0)?;
    r.blank();
    (r.at == b.len()).then_some(node)
}
