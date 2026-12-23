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

//! The link budgets (the bounds page). A run, a root outside the tool
//! trees and the outside roots together are asked first and refuse with no
//! sweep, since a caller at its own bound frees nothing by sweeping; only
//! a full rooted pool sweeps. The rooted and the unrooted pools are apart,
//! so rooted runs never take the links of the desktop, nor the reverse.

use super::super::links::{MAX_LINKS, OWNER_LINKS};
use super::super::types::{Store, StoreError, StoreResult};
use super::stamp::{under, Stamp};
use crate::store::owned::tool_tree_of;

/// The stamped links of one run `<tree>/<w>.<n>`, its tool and children
/// together, so no child takes more than the run has.
pub const RUN_LINKS: usize = 128;
/// The stamped links of one root outside the tool trees.
pub const STAMP_LINKS: usize = 32;
/// The stamped links of every root outside the tool trees together.
pub const OUTSIDE_LINKS: usize = 128;
/// The stamped links of every rooted maker together.
pub const ROOTED_LINKS: usize = 512;

/// What a stamp is counted against.
enum Pool<'s> {
    /// The run `<tree>/<w>.<n>` the stamp lies in.
    Run(&'s str),
    /// No tool tree holds the stamp.
    Outside,
}

/// The pool of `stamp`; None for a stamp that is a tool tree itself, which
/// lies in no run and which `rooted_place` already refuses.
fn pool_of(stamp: &Stamp) -> Option<Pool<'_>> {
    let s = stamp.as_str();
    let Some(tree) = tool_tree_of(s) else { return Some(Pool::Outside) };
    let rest = s.get(tree.len()..)?.strip_prefix('/')?;
    let first = rest.split('/').next().filter(|f| !f.is_empty())?;
    s.get(..tree.len().checked_add(1)?.checked_add(first.len())?).map(Pool::Run)
}

impl Store {
    /// Whether one more link stamped `stamp` by `owner` fits; ENOSPC when it
    /// does not, after the one sweep a full rooted pool asks.
    pub(super) fn link_room(&mut self, stamp: Option<&Stamp>, owner: u32) -> StoreResult<()> {
        let Some(stamp) = stamp else {
            let unstamped = self.links.values().filter(|l| l.stamp.is_none());
            let (all, own) = unstamped.fold((0usize, 0usize), |(all, own), l| {
                (all.saturating_add(1), own.saturating_add(usize::from(l.owner == owner)))
            });
            return if all >= MAX_LINKS || own >= OWNER_LINKS {
                Err(StoreError::Full)
            } else {
                Ok(())
            };
        };
        let stamps = || self.links.values().filter_map(|l| l.stamp.as_ref());
        let full = match pool_of(stamp).ok_or(StoreError::NotPermitted)? {
            Pool::Run(run) => stamps().filter(|s| under(run, s.as_str())).count() >= RUN_LINKS,
            Pool::Outside => {
                let outside = || stamps().filter(|s| tool_tree_of(s.as_str()).is_none());
                outside().filter(|s| *s == stamp).count() >= STAMP_LINKS
                    || outside().count() >= OUTSIDE_LINKS
            }
        };
        if full {
            return Err(StoreError::Full);
        }
        if self.rooted_links() >= ROOTED_LINKS {
            self.sweep_links();
        }
        if self.rooted_links() >= ROOTED_LINKS {
            return Err(StoreError::Full);
        }
        Ok(())
    }

    fn rooted_links(&self) -> usize {
        self.links.values().filter(|l| l.stamp.is_some()).count()
    }
}
