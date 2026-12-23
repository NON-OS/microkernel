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

//! The moves of links, checked again from where they land: a relative
//! target is read from where its link stands, so a move changes where it
//! leads (the use page, moves). One failure moves nothing.

use alloc::string::String;

use super::super::links::at_or_below;
use super::super::types::{Store, StoreError, StoreResult};
use super::fold::parent_of;
use super::fold_within;
use super::place::may_stand;

/// The longest name a move may give a link, as the longest path a
/// request names: a directory moved to a longer name lengthens every link
/// name below it.
pub const MAX_NAME: usize = 255;

impl Store {
    /// Whether every link that a rename of `old` to `new` moves, `old`
    /// itself or one below it, may stand at its new name and, stamped,
    /// read its target from there under its stamp, `trees` the hidden
    /// trees. ENAMETOOLONG for a new name past `MAX_NAME`, EPERM for a
    /// place or reading refused.
    pub fn links_may_move<'a>(
        &self,
        old: &str,
        new: &str,
        trees: impl Iterator<Item = &'a str> + Clone,
    ) -> StoreResult<()> {
        for (name, link) in self.links.iter().filter(|(name, _)| at_or_below(name, old)) {
            let rest = name.get(old.len()..).ok_or(StoreError::Inval)?;
            let moved: String = [new, rest].concat();
            if moved.len() > MAX_NAME {
                return Err(StoreError::NameTooLong);
            }
            if !may_stand(link.stamp.as_ref(), &moved, trees.clone()) {
                return Err(StoreError::NotPermitted);
            }
            if let Some(stamp) = &link.stamp {
                let read = fold_within(stamp, parent_of(&moved), &link.target, trees.clone());
                read.ok_or(StoreError::NotPermitted)?;
            }
        }
        Ok(())
    }
}
