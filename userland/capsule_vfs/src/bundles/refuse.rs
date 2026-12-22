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

//! What a mount that failed leaves: a refusal held for the vfs life, with
//! every bundle that names the refused one as a part, or a try to make
//! again a second later.

use alloc::vec::Vec;

use super::shelf::{note, Mounted, Slot, State};
use super::start::now_ms;
use super::table_read::Why;
use crate::store::StoreError;

impl State {
    /// The error a client gets for the mount of bundle `i` that failed.
    pub(super) fn failed(&mut self, i: usize, why: Why) -> StoreError {
        match why {
            Why::Refused(reason) => {
                self.refuse(i, reason);
                StoreError::Io
            }
            Why::Later(e) => {
                if let Some(slot @ Slot::Unmounted { .. }) = self.slots.get_mut(i) {
                    *slot = Slot::Unmounted { tried_ms: Some(now_ms()) };
                }
                e
            }
        }
    }

    /// Bundle `i` never served again this vfs life, nor any bundle that
    /// names it as a part, their tables freed. A part names no part, so
    /// one step reaches every bundle served with it.
    pub(super) fn refuse(&mut self, i: usize, why: &str) {
        self.drop_slot(i, why);
        let named: Vec<usize> = (self.slots.iter().enumerate())
            .filter_map(|(j, s)| match s {
                Slot::Mounted(m) if m.parts.contains(&i) => Some(j),
                Slot::Mounted(_)
                | Slot::Waiting { .. }
                | Slot::Unmounted { .. }
                | Slot::Refused => None,
            })
            .collect();
        for j in named {
            self.drop_slot(j, "a part refused");
        }
    }

    fn drop_slot(&mut self, i: usize, why: &str) {
        let listing = self.listing.as_deref().unwrap_or(&[]);
        note(listing.get(i).map_or("a bundle", |l| l.name.as_str()), why);
        let Some(slot) = self.slots.get_mut(i) else { return };
        let freed = match slot {
            Slot::Mounted(Mounted { table, .. }) | Slot::Waiting { table, .. } => table.held(),
            Slot::Unmounted { .. } | Slot::Refused => 0,
        };
        *slot = Slot::Refused;
        self.held = self.held.saturating_sub(freed);
    }
}
