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

//! What the link resolver may ask at pack time: which pages ship, which
//! are left out, their anchors, and the repository.

use alloc::string::String;
use alloc::vec::Vec;

use super::links::Tree;
use crate::block::Block;
use crate::{outline, parse};

/// A page: its path, its anchors and its source.
pub(super) type Page<'a> = (&'a str, Vec<String>, &'a str);

pub(super) struct Known<'a> {
    pub shipped: Vec<Page<'a>>,
    pub others: Vec<Page<'a>>,
    pub in_repo: &'a dyn Fn(&str) -> bool,
}

impl Tree for Known<'_> {
    fn shipped(&self, page: &str) -> Option<usize> {
        self.shipped.iter().position(|(p, ..)| *p == page)
    }
    fn unshipped(&self, page: &str) -> bool {
        self.others.iter().any(|(p, ..)| *p == page)
    }
    fn has_anchor(&self, page: &str, anchor: &str) -> bool {
        let all = self.shipped.iter().chain(self.others.iter());
        all.filter(|(p, ..)| *p == page).any(|(_, a, _)| a.iter().any(|x| x == anchor))
    }
    fn section_of(&self, page: &str, line: usize) -> Option<String> {
        let mut all = self.shipped.iter().chain(self.others.iter());
        let (_, _, src) = all.find(|(p, ..)| *p == page)?;
        let end = src.split_inclusive('\n').take(line).map(str::len).sum::<usize>();
        if line == 0 || src.lines().count() < line {
            return None;
        }
        Some(outline(&parse(&src[..end])).pop().map(|h| h.anchor).unwrap_or_default())
    }
    fn in_repo(&self, path: &str) -> bool {
        (self.in_repo)(path)
    }
}

pub(super) fn anchors(blocks: &[Block]) -> Vec<String> {
    let mut v: Vec<String> = outline(blocks).into_iter().map(|h| h.anchor).collect();
    v.extend(crate::anchors(blocks).into_iter().map(|(name, _)| name));
    v
}
