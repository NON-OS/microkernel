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

//! A search run a page at a time (the store's paged search): the hits
//! appear as each page brings them, and the search stops between any two
//! pages. Pure over a page source, so a host proof drives it.

use alloc::string::String;
use alloc::vec::Vec;

/// One hit: kind, line, path.
pub type Hit = (u32, u32, String);

/// The most hits a search keeps.
pub const MAX_HITS: usize = 256;

/// A search under way: the name its next page goes on after.
pub struct Search {
    pub after: Option<String>,
}

/// What a page came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Going,
    Done,
}

/// Ask `page` for the next page of `search`, given the name to go on after
/// and the hits there is room for, and add what it brings to `hits`, those
/// under `reserved` (the manager's own sidecars) left out. Done once the
/// store has examined every file, `hits` is full, or a page failed: a failed
/// page ends the search with the hits so far.
pub fn step<P>(search: &mut Search, hits: &mut Vec<Hit>, reserved: &str, page: P) -> Step
where
    P: FnOnce(Option<&str>, u32) -> Result<(Vec<Hit>, Option<String>), &'static str>,
{
    let room = MAX_HITS.saturating_sub(hits.len());
    if room == 0 {
        return Step::Done;
    }
    let Ok((got, next)) = page(search.after.as_deref(), room as u32) else { return Step::Done };
    let shown = got.into_iter().filter(|(_, _, p)| !p.starts_with(reserved));
    hits.extend(shown.take(room));
    search.after = next;
    if search.after.is_none() || hits.len() >= MAX_HITS {
        Step::Done
    } else {
        Step::Going
    }
}
