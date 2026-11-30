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

//! One credential.
//!
//! An entry is not bound to a workbench: workbench labels restart every
//! boot, so a label sealed in would name some other workbench after a
//! reboot. Which workbench may use an entry is decided per boot, by the
//! person, through the kernel's own grant (`Asker::granted`).

use alloc::vec::Vec;

use crate::field::{self, FieldError};
use crate::wipe::wipe;

/// A token for one host and path prefix. The token
/// is wiped when the entry is dropped; the entry has no Debug or Display,
/// so it cannot be printed by accident.
pub struct Entry {
    /// Bumped each time a slot is enrolled, and recorded in the sealed index,
    /// so an older blob for the same slot is refused on load.
    pub generation: u32,
    /// The UTC day (days since 1970-01-01) it was enrolled.
    pub enrolled_day: u32,
    /// The last UTC day it may be released, or 0 for no expiry.
    pub expiry_day: u32,
    pub host: Vec<u8>,
    pub prefix: Vec<u8>,
    pub user: Vec<u8>,
    pub token: Vec<u8>,
}

impl Entry {
    /// Every field checked as `field` checks it.
    pub fn check(&self) -> Result<(), FieldError> {
        field::host(&self.host)?;
        field::path(&self.prefix, field::PREFIX_MAX)?;
        field::user(&self.user)?;
        field::token(&self.token)
    }

    /// Whether the entry may still be released on `today`.
    pub fn live(&self, today: u32) -> bool {
        self.expiry_day == 0 || today <= self.expiry_day
    }
}

impl Entry {
    /// Zero the token in place.
    pub fn wipe_token(&mut self) {
        wipe(&mut self.token);
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.wipe_token();
    }
}
