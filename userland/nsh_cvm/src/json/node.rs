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

//! What the reader gives: each value with the exact bytes it was read from,
//! which is what a signature over part of a document covers.

use alloc::vec::Vec;

/// One JSON value. Strings hold their bytes between the quotes; the reader
/// takes no escape, so these are the characters as written. Numbers are
/// non-negative integers that fit in a u64.
#[derive(Debug, PartialEq, Eq)]
pub enum Value<'a> {
    Object(Vec<(&'a [u8], Node<'a>)>),
    Array(Vec<Node<'a>>),
    Str(&'a [u8]),
    Int(u64),
    Bool(bool),
    Null,
}

/// A value and the bytes of the document it spans, from its first byte to
/// its last, with no surrounding white space.
#[derive(Debug, PartialEq, Eq)]
pub struct Node<'a> {
    pub value: Value<'a>,
    pub raw: &'a [u8],
}

impl<'a> Node<'a> {
    /// The member named `key` of an object; None for any other value or a
    /// name the object does not hold.
    pub fn get(&self, key: &[u8]) -> Option<&Node<'a>> {
        match &self.value {
            Value::Object(m) => m.iter().find(|(k, _)| *k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn str(&self) -> Option<&'a [u8]> {
        match self.value {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn int(&self) -> Option<u64> {
        match self.value {
            Value::Int(n) => Some(n),
            _ => None,
        }
    }

    pub fn items(&self) -> Option<&[Node<'a>]> {
        match &self.value {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }
}
