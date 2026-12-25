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

//! Paging a directory's children: each page holds the names after the last
//! one the page before it gave, in byte order, so the pages together are
//! the whole directory however many names it holds. Pure, so a proof crate
//! holds it.

use alloc::string::String;
use alloc::vec::Vec;

/// The most pages one listing asks for: 64 pages of 64 KiB hold every name
/// the store keeps, at the longest a name may be.
pub const MAX_PAGES: usize = 64;

/// The child name an entry of `dir`'s listing names: `<dir>/<name>`, with a
/// `/` after a directory.
pub fn child_name<'a>(dir: &str, entry: &'a str) -> Option<&'a str> {
    let base = dir.trim_end_matches('/');
    let name = entry.strip_prefix(base)?.strip_prefix('/')?.trim_end_matches('/');
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// Every child of `dir`, a page at a time from `fetch`, which is given the
/// name to list after (`None` for the first page). The listing ends at the
/// first empty page; a page whose last name does not come after the one
/// before it, or one past MAX_PAGES, is refused, never looped on.
pub fn all_pages<E>(
    dir: &str,
    mut fetch: impl FnMut(Option<&str>) -> Result<Vec<String>, E>,
    refused: E,
) -> Result<Vec<String>, E> {
    let mut out: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    for _ in 0..MAX_PAGES {
        let page = fetch(after.as_deref())?;
        let Some(last) = page.last() else { return Ok(out) };
        let Some(next) = child_name(dir, last) else { return Err(refused) };
        if after.as_deref().is_some_and(|a| next <= a) {
            return Err(refused);
        }
        after = Some(String::from(next));
        out.extend(page);
    }
    Err(refused)
}
