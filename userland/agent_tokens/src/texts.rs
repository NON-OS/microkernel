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

//! A list of texts read once and looked up by place or by text, kept in three
//! blocks however many there are. One allocation a text made a vocabulary of
//! hundreds of thousands of small blocks, and the heap of a capsule walks its
//! free holes to give each back: a model took minutes to close, its engine
//! answering nobody.

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

pub struct Texts {
    /// Every text, one after the other.
    all: String,
    /// Where each ends.
    ends: Vec<u32>,
    /// The places, in the order of their texts; of equal texts the later
    /// place is later.
    sorted: Vec<u32>,
}

impl Texts {
    /// The texts of `list`; None past what a u32 counts.
    pub fn of<S: AsRef<str>>(list: impl Iterator<Item = S>) -> Option<Texts> {
        let (mut all, mut ends) = (String::new(), Vec::new());
        for t in list {
            all.push_str(t.as_ref());
            ends.push(u32::try_from(all.len()).ok()?);
        }
        let n = u32::try_from(ends.len()).ok()?;
        let mut out = Texts { all, ends, sorted: Vec::new() };
        let mut sorted: Vec<u32> = (0..n).collect();
        sorted.sort_unstable_by(|&a, &b| out.get(a).cmp(&out.get(b)).then(a.cmp(&b)));
        out.sorted = sorted;
        Some(out)
    }

    /// The text at `place`.
    pub fn get(&self, place: u32) -> Option<&str> {
        let i = usize::try_from(place).ok()?;
        let end = *self.ends.get(i)? as usize;
        let start = i.checked_sub(1).map_or(0, |before| self.ends[before] as usize);
        self.all.get(start..end)
    }

    /// Every text, in the order given.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        (0..).map_while(|i| self.get(i))
    }

    /// The last place whose text is `parts` joined, compared with nothing
    /// allocated.
    pub fn find<const N: usize>(&self, parts: [&str; N]) -> Option<u32> {
        let past = self.sorted.partition_point(|&i| self.order(i, &parts) != Ordering::Greater);
        let at = *self.sorted.get(past.checked_sub(1)?)?;
        (self.order(at, &parts) == Ordering::Equal).then_some(at)
    }

    /// The text at `place` against `parts` joined.
    fn order(&self, place: u32, parts: &[&str]) -> Ordering {
        let text = self.get(place).unwrap_or("");
        text.bytes().cmp(parts.iter().flat_map(|p| p.bytes()))
    }
}
