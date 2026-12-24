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

//! Reads back what `put.rs` writes. A short or malformed input reads as
//! `None`, never a panic.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, Inline, ListItem, MAX_NEST};

/// How deeply block and span lists may nest in a tree read back: a parsed
/// page nests quotes and lists, then spans, each to MAX_NEST.
const MAX_DEPTH: usize = 2 * MAX_NEST + 4;

/// Elements reserved ahead of reading them: a count may be as large as the
/// bytes left, and a reservation per nested list of that many blocks,
/// each tens of bytes, asked for far more than the buffer.
const RESERVE: usize = 16;

/// A reading position in an encoded buffer.
pub struct Cursor<'a> {
    pub(crate) buf: &'a [u8],
    pub(crate) at: usize,
    depth: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Cursor::at(buf, 0)
    }

    pub(crate) fn at(buf: &'a [u8], at: usize) -> Self {
        Cursor { buf, at, depth: 0 }
    }

    /// Run `read` one level deeper; `None` past MAX_DEPTH, where a forged
    /// tree of nested quotes or emphasis would otherwise end the reader.
    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth >= MAX_DEPTH {
            return None;
        }
        self.depth += 1;
        let got = read(self);
        self.depth -= 1;
        got
    }

    pub(crate) fn byte(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    pub(crate) fn uint(&mut self) -> Option<u32> {
        let mut v = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.byte()?;
            v |= u32::from(b & 0x7f).checked_shl(shift)?;
            if b & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }

    pub(crate) fn str(&mut self) -> Option<&'a str> {
        let n = self.uint()? as usize;
        let s = self.buf.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        core::str::from_utf8(s).ok()
    }

    /// A count that cannot exceed the bytes left, so a forged count cannot
    /// make a reader reserve more than the buffer holds.
    fn count(&mut self) -> Option<usize> {
        let n = self.uint()? as usize;
        (n <= self.buf.len() - self.at).then_some(n)
    }

    pub fn blocks(&mut self) -> Option<Vec<Block>> {
        self.nested(Self::read_blocks)
    }

    fn read_blocks(&mut self) -> Option<Vec<Block>> {
        let n = self.count()?;
        let mut out = Vec::with_capacity(n.min(RESERVE));
        for _ in 0..n {
            out.push(match self.byte()? {
                1 => Block::Heading { level: self.byte()?, text: self.spans()? },
                2 => Block::Paragraph(self.spans()?),
                3 => Block::Code { lang: self.str()?.into(), text: self.str()?.into() },
                4 => {
                    let start = self.uint()?.checked_sub(1);
                    let k = self.count()?;
                    let mut items = Vec::with_capacity(k.min(RESERVE));
                    for _ in 0..k {
                        items.push(ListItem { text: self.spans()?, children: self.blocks()? });
                    }
                    Block::List { start, items }
                }
                5 => Block::Quote(self.blocks()?),
                6 => {
                    let mut rows = Vec::new();
                    for _ in 0..self.count()? {
                        let cells =
                            (0..self.count()?).map(|_| self.spans()).collect::<Option<Vec<_>>>()?;
                        rows.push(cells);
                    }
                    let head = if rows.is_empty() { Vec::new() } else { rows.remove(0) };
                    Block::Table { head, rows }
                }
                7 => Block::Rule,
                _ => return None,
            });
        }
        Some(out)
    }

    pub fn spans(&mut self) -> Option<Vec<Inline>> {
        self.nested(Self::read_spans)
    }

    fn read_spans(&mut self) -> Option<Vec<Inline>> {
        let n = self.count()?;
        let mut out = Vec::with_capacity(n.min(RESERVE));
        for _ in 0..n {
            out.push(match self.byte()? {
                1 => Inline::Text(String::from(self.str()?)),
                2 => Inline::Code(String::from(self.str()?)),
                3 => Inline::Emph(self.spans()?),
                4 => Inline::Strong(self.spans()?),
                5 => Inline::Link { target: self.str()?.into(), text: self.spans()? },
                6 => Inline::Anchor(String::from(self.str()?)),
                _ => return None,
            });
        }
        Some(out)
    }
}
