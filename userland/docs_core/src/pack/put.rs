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

//! The byte form of a block tree: a tag byte per block and per span, LEB128
//! lengths and counts, UTF-8 strings. The reader is `cursor.rs`.

use alloc::vec::Vec;

use crate::block::{Block, Inline};

pub(crate) fn put_uint(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

pub(crate) fn put_str(out: &mut Vec<u8>, s: &str) {
    put_uint(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

/// Append the encoding of `blocks` to `out`.
pub fn put_blocks(out: &mut Vec<u8>, blocks: &[Block]) {
    put_uint(out, blocks.len() as u32);
    for b in blocks {
        match b {
            Block::Heading { level, text } => {
                out.extend_from_slice(&[1, *level]);
                put_spans(out, text);
            }
            Block::Paragraph(t) => {
                out.push(2);
                put_spans(out, t);
            }
            Block::Code { lang, text } => {
                out.push(3);
                put_str(out, lang);
                put_str(out, text);
            }
            Block::List { start, items } => {
                out.push(4);
                put_uint(out, start.map_or(0, |s| s.saturating_add(1)));
                put_uint(out, items.len() as u32);
                for it in items {
                    put_spans(out, &it.text);
                    put_blocks(out, &it.children);
                }
            }
            Block::Quote(v) => {
                out.push(5);
                put_blocks(out, v);
            }
            Block::Table { head, rows } => {
                out.push(6);
                put_uint(out, rows.len() as u32 + 1);
                for row in core::iter::once(head).chain(rows.iter()) {
                    put_uint(out, row.len() as u32);
                    row.iter().for_each(|c| put_spans(out, c));
                }
            }
            Block::Rule => out.push(7),
        }
    }
}

pub(crate) fn put_spans(out: &mut Vec<u8>, spans: &[Inline]) {
    put_uint(out, spans.len() as u32);
    for s in spans {
        match s {
            Inline::Text(t) => {
                out.push(1);
                put_str(out, t);
            }
            Inline::Code(t) => {
                out.push(2);
                put_str(out, t);
            }
            Inline::Emph(v) | Inline::Strong(v) => {
                out.push(if matches!(s, Inline::Emph(_)) { 3 } else { 4 });
                put_spans(out, v);
            }
            Inline::Link { target, text } => {
                out.push(5);
                put_str(out, target);
                put_spans(out, text);
            }
            Inline::Anchor(name) => {
                out.push(6);
                put_str(out, name);
            }
        }
    }
}
