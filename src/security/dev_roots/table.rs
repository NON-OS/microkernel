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

//! The developer-root table: `MAX_DEV_ROOTS` slots of `DevRoot`. A root is
//! whole (a developer tree, or the own root of this machine, enrolled at the
//! console or in setup) or pinned to one release (release.rs). Full refuses; nothing
//! is evicted.

use spin::Mutex;

use super::release_rule::{Pin, Refusal, MAX_RELEASE, MAX_ROOTS};

/// Few on purpose. A machine with dozens of signing authorities has no
/// meaningful notion of who vouched for what, and enrolment is a deliberate
/// act, not something that should accumulate quietly. Sixteen holds the own
/// root of this machine and the releases a person installed from elsewhere.
pub const MAX_DEV_ROOTS: usize = MAX_ROOTS;

#[derive(Clone, Copy)]
pub(super) struct DevRoot {
    pub root: [u8; 32],
    pub used: bool,
    /// Some for a release root: the one app and caps it admits.
    pub pin: Option<Pin>,
}

pub(super) struct Table {
    pub roots: [DevRoot; MAX_DEV_ROOTS],
}

impl Table {
    const fn new() -> Self {
        const EMPTY: DevRoot = DevRoot { root: [0u8; 32], used: false, pin: None };
        Self { roots: [EMPTY; MAX_DEV_ROOTS] }
    }

    /// Returns the slot, or None when full or the root is held pinned.
    /// Enrolling the same key twice is not an error worth failing a session
    /// over, but it must not consume a second slot, nor widen a release
    /// root into a whole one.
    pub(super) fn insert(&mut self, root: [u8; 32]) -> Option<u8> {
        if let Some(i) = self.roots.iter().position(|s| s.used && s.root == root) {
            return self.roots[i].pin.is_none().then_some(i as u8);
        }
        self.place(DevRoot { root, used: true, pin: None })
    }

    /// Enrol `root` pinned to `pin`: refused when the root is held in any
    /// form, or no slot is free to a release.
    pub(super) fn insert_pinned(&mut self, root: [u8; 32], pin: Pin) -> Result<u8, Refusal> {
        if self.find(&root).is_some() {
            return Err(Refusal::Taken);
        }
        if self.release_full() {
            return Err(Refusal::Full);
        }
        self.place(DevRoot { root, used: true, pin: Some(pin) }).ok_or(Refusal::Full)
    }

    /// The release roots held now.
    pub(super) fn releases(&self) -> usize {
        self.roots.iter().filter(|s| s.used && s.pin.is_some()).count()
    }

    /// No release root may be added: `MAX_RELEASE` are held, or the table
    /// is full. The rest are kept for the console.
    pub(super) fn release_full(&self) -> bool {
        self.releases() >= MAX_RELEASE || self.is_full()
    }

    fn place(&mut self, entry: DevRoot) -> Option<u8> {
        let i = self.roots.iter().position(|s| !s.used)?;
        self.roots[i] = entry;
        Some(i as u8)
    }

    /// Checked before a challenge is shown, so a user is never asked to
    /// approve an enrolment that cannot be stored.
    pub(super) fn is_full(&self) -> bool {
        self.roots.iter().all(|s| s.used)
    }

    /// Remove a whole root. A release root is removed by `remove_pinned`
    /// alone, so withdrawing the local root never touches one.
    pub(super) fn remove(&mut self, root: &[u8; 32]) {
        for slot in self.roots.iter_mut().filter(|s| s.used && s.pin.is_none() && &s.root == root) {
            *slot = DevRoot { root: [0u8; 32], used: false, pin: None };
        }
    }

    /// Remove the release root `root`; its pin, or None when it is held by
    /// no release.
    pub(super) fn remove_pinned(&mut self, root: &[u8; 32]) -> Option<Pin> {
        let slot = self.roots.iter_mut().find(|s| s.used && s.pin.is_some() && &s.root == root)?;
        let pin = slot.pin;
        *slot = DevRoot { root: [0u8; 32], used: false, pin: None };
        pin
    }

    pub(super) fn find(&self, root: &[u8; 32]) -> Option<u8> {
        self.roots.iter().position(|s| s.used && &s.root == root).map(|i| i as u8)
    }

    /// The slot and pin of the release root `root`.
    pub(super) fn pinned(&self, root: &[u8; 32]) -> Option<(u8, Pin)> {
        let i = self.roots.iter().position(|s| s.used && &s.root == root)?;
        self.roots[i].pin.map(|p| (i as u8, p))
    }
}

pub(super) static TABLE: Mutex<Table> = Mutex::new(Table::new());
