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

//! Open files of the bundles: a handle names one file and a position and
//! is used only by the process that opened it. Handles live apart from the
//! handles of the store, at `FD_BASE` up, below those of /pkg.

use super::shelf::{Open, Shelf, Slot, State};
use super::spot::{spot, Spot};
use super::tree::Node;
use crate::store::StoreError;

const FD_BASE: u32 = 0x2000_0000;
/// Handles open at once, and the most one process holds, so it takes
/// sixteen processes to hold them all, as many as the store fd table.
pub(super) const HANDLES: usize = 1024;
const PER_OWNER: usize = 64;

/// Whether `fd` names a handle of the bundles.
pub fn is_bundle_fd(fd: u32) -> bool {
    slot_of(fd).is_some()
}

pub(super) fn slot_of(fd: u32) -> Option<usize> {
    let slot = usize::try_from(fd.checked_sub(FD_BASE)?).ok()?;
    (slot < HANDLES).then_some(slot)
}

impl Shelf {
    /// A handle on the file at `path`; EROFS for an open that would write.
    pub fn open(&self, path: &str, owner: u32, writes: bool) -> Result<u32, StoreError> {
        if writes {
            return Err(StoreError::ReadOnly);
        }
        let Spot::In(name, inside) = spot(path)? else { return Err(StoreError::IsDir) };
        let mut st = self.state.borrow_mut();
        if st.open.iter().flatten().filter(|o| o.owner == owner).count() >= PER_OWNER {
            return Err(StoreError::OwnerHandles);
        }
        let slot = st.open.iter().position(Option::is_none).ok_or(StoreError::AllHandles)?;
        let fd = u32::try_from(slot).ok().and_then(|s| FD_BASE.checked_add(s));
        let fd = fd.ok_or(StoreError::AllHandles)?;
        let (mount, node) = st.node(&name, inside)?;
        let Node::File { from, offset, len, .. } = node else { return Err(StoreError::IsDir) };
        let open = Open { owner, mount, from, offset, len, pos: 0 };
        let held = st.open.get_mut(slot).ok_or(StoreError::AllHandles)?;
        *held = Some(open);
        Ok(fd)
    }

    pub fn close(&self, fd: u32, owner: u32) -> Result<(), StoreError> {
        let mut st = self.state.borrow_mut();
        st.handle(fd, owner)?;
        let held = slot_of(fd).and_then(|s| st.open.get_mut(s)).ok_or(StoreError::BadFd)?;
        *held = None;
        Ok(())
    }

    /// Closes every handle whose owner `alive` says has ended; how many.
    pub fn close_ended(&self, alive: impl Fn(u32) -> bool) -> usize {
        let mut st = self.state.borrow_mut();
        let ended = st.open.iter_mut().filter(|o| o.as_ref().is_some_and(|o| !alive(o.owner)));
        ended.map(|o| *o = None).count()
    }
}

impl State {
    pub(super) fn handle(&mut self, fd: u32, owner: u32) -> Result<&mut Open, StoreError> {
        match slot_of(fd).and_then(|s| self.open.get_mut(s)) {
            Some(Some(o)) if o.owner == owner => Ok(o),
            Some(_) | None => Err(StoreError::BadFd),
        }
    }

    /// Whether bundle `i` is still served: a handle on a bundle refused
    /// since it opened, or on a part of one, reads nothing more.
    pub(super) fn serves(&self, i: usize) -> bool {
        matches!(self.slots.get(i), Some(Slot::Mounted(_)))
    }
}
