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

//! What each of the client's ids names, and the version it was made at,
//! which bounds the events it may be sent. A global takes the version the
//! client binds (bind.rs); anything a request makes takes the version of
//! the object the request was sent to (object_version.rs).

use alloc::vec::Vec;

use super::super::clip::offer::SERVER_START;
use super::{Object, MAX_OBJECTS};

pub struct Objects {
    pub(super) slots: Vec<(u32, Object, u32)>,
    /// The version of the object the request being served was sent to.
    pub(super) on: u32,
    /// Set once the client is told of a fatal error (object_life.rs).
    pub(super) failed: bool,
    /// A new id the client gave that already names a live object: libwayland
    /// ends a client for that, and so does serve.rs once the request is done.
    pub(super) clash: Option<u32>,
}

impl Objects {
    /// Object 1 is the display, always, before a client says anything.
    pub fn new() -> Objects {
        Objects { slots: alloc::vec![(1, Object::Display, 1)], on: 1, failed: false, clash: None }
    }

    pub fn get(&self, id: u32) -> Option<Object> {
        self.slots.iter().find(|s| s.0 == id).map(|s| s.1)
    }

    /// Every id that names `what`, oldest first.
    pub fn all(&self, what: Object) -> impl Iterator<Item = u32> + '_ {
        self.slots.iter().filter(move |s| s.1 == what).map(|s| s.0)
    }

    /// Record `id` as `what`, made by the request being served; false,
    /// recording nothing, when a new id would pass MAX_OBJECTS, when `id`
    /// names a live object, or the client has failed, so the request that
    /// asked for it makes nothing. An id is free again only after its
    /// delete_id (forget.rs), so a live one given again is the client's error.
    pub fn put(&mut self, id: u32, what: Object) -> bool {
        self.clients(id) && self.bound(id, what, self.on)
    }

    /// Record the id a client gave to wl_registry.bind; false as for put.
    pub fn bound_by_client(&mut self, id: u32, what: Object, version: u32) -> bool {
        self.clients(id) && self.bound(id, what, version)
    }

    /// Whether `id` is one a client may give as a new id: never null and
    /// never in the server's range, where the ids of offers and of pools
    /// kept for their buffers (shm.rs) live. libwayland ends a client that
    /// gives one, and so does serve.rs, through `clash`.
    fn clients(&mut self, id: u32) -> bool {
        if id == 0 || id >= SERVER_START {
            self.clash = self.clash.or(Some(id));
            return false;
        }
        true
    }

    /// Record `id` as `what` at `version`; false as for put. The server's
    /// own ids come here directly; a client's go through `clients` first.
    pub fn bound(&mut self, id: u32, what: Object, version: u32) -> bool {
        let full = self.slots.len() >= MAX_OBJECTS;
        if self.failed {
            return false;
        }
        if self.slots.iter().any(|s| s.0 == id) {
            self.clash = self.clash.or(Some(id));
            return false;
        }
        if full {
            return false;
        }
        self.slots.push((id, what, version));
        true
    }
}
