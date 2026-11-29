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

// Advisory file locks, which the store does not have: each call answers
// Unsupported rather than claiming a lock nothing holds.

use super::File;
use crate::fs::TryLockError;
use crate::io;

// The store has no file locks, and a lock that only looked held would let two
// programs believe each had the file to itself. Every lock call says so
// instead; a program that can go on unlocked can test for Unsupported.
fn no_locks() -> io::Error {
    io::const_error!(io::ErrorKind::Unsupported, "the NONOS store has no file locks")
}

impl File {
    pub fn lock(&self) -> io::Result<()> {
        Err(no_locks())
    }

    pub fn lock_shared(&self) -> io::Result<()> {
        Err(no_locks())
    }

    pub fn try_lock(&self) -> Result<(), TryLockError> {
        Err(TryLockError::Error(no_locks()))
    }

    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        Err(TryLockError::Error(no_locks()))
    }

    pub fn unlock(&self) -> io::Result<()> {
        Err(no_locks())
    }
}
