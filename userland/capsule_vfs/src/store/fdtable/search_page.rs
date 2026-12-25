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

//! A search a page at a time: each page examines at most PAGE_FILES files
//! and PAGE_BYTES of their text, in name order from just past the last
//! name the page before it examined, so a store of any size is searched in
//! steps that each end in a few milliseconds, and the asker can show the
//! hits as they come and stop between any two.

use alloc::vec::Vec;

use super::search::{asks, hit_of, needle};
use super::types::{File, Store};

/// The most files one page examines.
pub const PAGE_FILES: usize = 256;
/// The most file text one page reads for content.
pub const PAGE_BYTES: usize = 4 << 20;
/// The longest name a page goes by: one a reply can carry.
const NAME_MAX: usize = 255;

/// One page: its hits, and the name to go on after, None once every file
/// was examined.
pub type Page<'a> = (Vec<(u32, u32, &'a str)>, Option<&'a str>);

impl Store {
    /// The hits among the files after `after`, as `search` matches them,
    /// at most `max_hits`, in name order.
    pub fn search_page(
        &self,
        query: &str,
        flags: u32,
        max_hits: usize,
        after: Option<&str>,
    ) -> Page<'_> {
        let needle = needle(query, flags);
        if !asks(&needle, flags) || max_hits == 0 {
            return (Vec::new(), None);
        }
        let mut left: Vec<&File> = self
            .shown("/")
            .filter(|f| f.name.len() <= NAME_MAX && after.is_none_or(|a| f.name.as_str() > a))
            .collect();
        left.sort_by(|a, b| a.name.cmp(&b.name));
        let (mut hits, mut bytes) = (Vec::new(), 0usize);
        for (i, f) in left.iter().enumerate() {
            if i == PAGE_FILES || hits.len() == max_hits || bytes >= PAGE_BYTES {
                return (hits, Some(left[i - 1].name.as_str()));
            }
            bytes = bytes.saturating_add(f.data.len());
            if let Some((kind, line)) = hit_of(f, &needle, flags) {
                hits.push((kind, line, f.name.as_str()));
            }
        }
        (hits, None)
    }
}
