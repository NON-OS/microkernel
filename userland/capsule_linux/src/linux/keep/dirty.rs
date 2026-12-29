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

//! What changed in a kept home since its last record, with no I/O: the
//! byte ranges each file was written in and its length, and the removes and
//! renames in the order they came. A file's changes go into the delta of its
//! own fsync; removes and renames go with the next fsync of anything, as
//! Linux makes them durable only then.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::record::Step;

/// The most ranges one file keeps before they are taken as one: a long run
/// of scattered writes is sent as the span that holds them.
const RANGES_MAX: usize = 512;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
struct Changed {
    /// Written ranges, start and end, sorted and apart.
    ranges: Vec<(u64, u64)>,
    /// Its length was set: cut, grown or emptied.
    sized: bool,
}

#[derive(Default)]
pub struct Dirty {
    files: BTreeMap<Vec<u8>, Changed>,
    /// Removes and renames, in order.
    names: Vec<Step>,
}

impl Dirty {
    pub fn wrote(&mut self, path: &[u8], at: u64, len: u64) {
        if len == 0 {
            return;
        }
        let c = self.files.entry(path.to_vec()).or_default();
        let (mut a, mut b) = (at, at.saturating_add(len));
        c.ranges.retain(|&(x, y)| {
            let apart = y < a || x > b;
            if !apart {
                a = a.min(x);
                b = b.max(y);
            }
            apart
        });
        let at = c.ranges.partition_point(|&(x, _)| x < a);
        c.ranges.insert(at, (a, b));
        if c.ranges.len() > RANGES_MAX {
            let span = (c.ranges[0].0, c.ranges[c.ranges.len() - 1].1);
            c.ranges = alloc::vec![span];
        }
    }

    pub fn sized(&mut self, path: &[u8], len: u64) {
        let c = self.files.entry(path.to_vec()).or_default();
        c.sized = true;
        c.ranges.retain_mut(|r| {
            r.1 = r.1.min(len);
            r.0 < r.1
        });
    }

    pub fn removed(&mut self, path: &[u8]) {
        self.files.remove(path);
        self.names.push(Step::Remove { path: path.to_vec() });
    }

    pub fn renamed(&mut self, from: &[u8], to: &[u8]) {
        self.files.remove(to);
        if let Some(c) = self.files.remove(from) {
            self.files.insert(to.to_vec(), c);
        }
        self.names.push(Step::Rename { path: from.to_vec(), to: to.to_vec() });
    }

    /// The steps an fsync of `path`, whose bytes are now `data`, makes
    /// durable: the removes and renames so far, then its length and every
    /// range written. Nothing is taken until `done`.
    pub fn steps(&self, path: Option<&[u8]>, data: &[u8]) -> Vec<Step> {
        let mut out = self.names.clone();
        let Some((path, c)) = path.and_then(|p| Some((p, self.files.get(p)?))) else {
            return out;
        };
        let len = data.len() as u64;
        if c.sized || c.ranges.last().is_some_and(|r| r.1 >= len) {
            out.push(Step::Size { path: path.to_vec(), size: len });
        }
        for &(a, b) in &c.ranges {
            let b = b.min(len);
            if a < b {
                let bytes = data[a as usize..b as usize].to_vec();
                out.push(Step::Write { path: path.to_vec(), offset: a, bytes });
            }
        }
        out
    }

    /// The steps of `steps` are on the disk.
    pub fn done(&mut self, path: Option<&[u8]>) {
        self.names.clear();
        if let Some(p) = path {
            self.files.remove(p);
        }
    }

    pub fn is_clean(&self) -> bool {
        self.files.is_empty() && self.names.is_empty()
    }
}
