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

//! What vfs holds of the bundles: the list, each bundle mounted or not,
//! the bytes of the tables it keeps, and the open handles. Every bound is
//! fixed: 64 bundles, `TABLE_BUDGET` of tables, `HANDLES` handles.

use alloc::format;
use alloc::vec::Vec;
use core::cell::RefCell;

use nonos_libc::slice::bytes::debug_line;
use nonos_toolchain_bundle::{Name, Table};

use super::handles::HANDLES;
use super::listing::{ask, Asked, Listed};
use crate::store::StoreError;

/// How long a list or a mount that got no answer waits before vfs asks the
/// kernel again, so a client asking in a loop costs a read a second.
const RETRY_MS: u64 = 1000;

pub struct Shelf {
    pub(super) state: RefCell<State>,
}

impl Default for Shelf {
    fn default() -> Self {
        let open = (0..HANDLES).map(|_| None).collect();
        let state = State { listing: None, asked_ms: None, slots: Vec::new(), held: 0, open };
        Shelf { state: RefCell::new(state) }
    }
}

pub(super) struct State {
    /// None until the kernel answers for its list.
    pub(super) listing: Option<Vec<Listed>>,
    pub(super) asked_ms: Option<u64>,
    /// One a listed bundle, by its index.
    pub(super) slots: Vec<Slot>,
    /// Bytes of the tables in `slots`, and of one being mounted.
    pub(super) held: usize,
    pub(super) open: Vec<Option<Open>>,
}

pub(super) enum Slot {
    /// Not read yet, or the last try got no answer at this time.
    Unmounted {
        tried_ms: Option<u64>,
    },
    Mounted(Mounted),
    /// Never served again this vfs life.
    Refused,
}

pub(super) struct Mounted {
    pub(super) table: Table,
    /// The bundles its parts name, by index, each mounted on its own.
    pub(super) parts: Vec<usize>,
}

/// A file open through bundle `mount`, its bytes in the body of `from`.
#[derive(Clone, Copy)]
pub(super) struct Open {
    pub(super) owner: u32,
    pub(super) mount: usize,
    pub(super) from: usize,
    pub(super) offset: u64,
    pub(super) len: u64,
    pub(super) pos: u64,
}

impl State {
    /// The bundles of this boot; EAGAIN while the kernel has not answered.
    pub(super) fn listed(&mut self) -> Result<&[Listed], StoreError> {
        if self.listing.is_none() {
            if self.asked_ms.is_some_and(recent) {
                return Err(StoreError::WouldBlock);
            }
            self.asked_ms = Some(now_ms());
            match ask() {
                Asked::Held(all) => {
                    self.slots = all.iter().map(|_| Slot::Unmounted { tried_ms: None }).collect();
                    self.listing = Some(all);
                }
                Asked::Later => return Err(StoreError::WouldBlock),
            }
        }
        Ok(self.listing.as_deref().unwrap_or(&[]))
    }

    /// The index of the bundle named `name`.
    pub(super) fn index_of(&mut self, name: &Name) -> Result<usize, StoreError> {
        self.listed()?.iter().position(|l| l.name == *name).ok_or(StoreError::NotFound)
    }
}

/// Whether `then` is under `RETRY_MS` ago.
pub(super) fn recent(then: u64) -> bool {
    now_ms().saturating_sub(then) < RETRY_MS
}

pub(super) fn now_ms() -> u64 {
    u64::try_from(nonos_libc::mk_time_millis()).unwrap_or(0)
}

/// One line on the log for what `what` lost, and why.
pub(super) fn note(what: &str, why: &str) {
    let _ = debug_line(format!("[VFS] toolchains: {what} refused: {why}\n").as_bytes());
}
