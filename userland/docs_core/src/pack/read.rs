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

//! The pack reader. `open` reads the tables once and keeps the words as
//! slices of the pack; a page block tree is decoded when the page opens.

use alloc::vec::Vec;

use super::cursor::Cursor;
use super::write::{MAGIC, VERSION};
use crate::block::Block;

/// A section of the pack: its title and its run of pages.
#[derive(Clone, Copy, Debug)]
pub struct Section<'a> {
    pub title: &'a str,
    pub first: usize,
    pub count: usize,
}

/// A page of the pack.
#[derive(Clone, Copy, Debug)]
pub struct Page<'a> {
    pub path: &'a str,
    pub title: &'a str,
    pub section: usize,
    at: usize,
    len: usize,
}

/// An opened pack.
pub struct Pack<'a> {
    pub sections: Vec<Section<'a>>,
    pub pages: Vec<Page<'a>>,
    /// Each word and the byte range of its postings.
    pub(crate) terms: Vec<(&'a str, usize, usize)>,
    pub(crate) buf: &'a [u8],
    blob: usize,
}

impl<'a> Pack<'a> {
    /// Read the tables of a pack; `None` for a pack that is not version 1
    /// or does not read to its end.
    pub fn open(buf: &'a [u8]) -> Option<Self> {
        if buf.get(..4)? != MAGIC || *buf.get(4)? != VERSION {
            return None;
        }
        let mut c = Cursor { buf, at: 5 };
        let mut sections = Vec::new();
        for _ in 0..c.uint()? {
            let title = c.str()?;
            sections.push(Section { title, first: c.uint()? as usize, count: c.uint()? as usize });
        }
        let mut pages = Vec::new();
        for _ in 0..c.uint()? {
            let (path, title) = (c.str()?, c.str()?);
            let section = c.uint()? as usize;
            let (at, len) = (c.uint()? as usize, c.uint()? as usize);
            pages.push(Page { path, title, section, at, len });
        }
        let mut terms = Vec::new();
        for _ in 0..c.uint()? {
            let word = c.str()?;
            let n = c.uint()? as usize;
            let end = c.at.checked_add(n).filter(|&e| e <= buf.len())?;
            terms.push((word, c.at, end));
            c.at = end;
        }
        let blob = c.at;
        let fits = |p: &Page| {
            p.at.checked_add(p.len)
                .and_then(|e| blob.checked_add(e))
                .is_some_and(|e| e <= buf.len())
        };
        let sane =
            sections.iter().all(|s| s.first.checked_add(s.count).is_some_and(|e| e <= pages.len()));
        (pages.iter().all(fits) && sane).then_some(Pack { sections, pages, terms, buf, blob })
    }

    /// The decoded block tree of page `i`.
    pub fn blocks(&self, i: usize) -> Option<Vec<Block>> {
        let p = self.pages.get(i)?;
        let start = self.blob + p.at;
        Cursor::new(&self.buf[start..start + p.len]).blocks()
    }

    /// The number of distinct words in the index.
    pub fn word_count(&self) -> usize {
        self.terms.len()
    }

    /// The index of the page at a `docs/`-relative path.
    pub fn find(&self, path: &str) -> Option<usize> {
        self.pages.iter().position(|p| p.path == path)
    }
}
