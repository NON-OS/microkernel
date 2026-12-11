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

// Advisory whole-file locks, as flock(2) keeps them, held by the store
// against this handle: shared by any number of handles or exclusive to one,
// and let go on unlock, when the handle closes, or when the process ends.
// The store never waits, it answers a conflicting lock EAGAIN, so a blocking
// lock asks again, 1 ms apart at first and backing off to 10 ms.

use super::File;
use crate::fs::TryLockError;
use crate::io;
use crate::sys::fs::nonos::transport::{LOCK_EX, LOCK_SH, LOCK_UN, OP_LOCK, call, getpid};
use crate::time::Duration;
use crate::vec::Vec;

impl File {
    pub fn lock(&self) -> io::Result<()> {
        self.lock_waiting(LOCK_EX)
    }

    pub fn lock_shared(&self) -> io::Result<()> {
        self.lock_waiting(LOCK_SH)
    }

    pub fn try_lock(&self) -> Result<(), TryLockError> {
        self.lock_once(LOCK_EX).map_err(held)
    }

    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        self.lock_once(LOCK_SH).map_err(held)
    }

    pub fn unlock(&self) -> io::Result<()> {
        self.lock_once(LOCK_UN)
    }

    fn lock_waiting(&self, mode: u8) -> io::Result<()> {
        let mut pause = Duration::from_millis(1);
        loop {
            match self.lock_once(mode) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    crate::thread::sleep(pause);
                    pause = (pause * 2).min(Duration::from_millis(10));
                }
                done => return done,
            }
        }
    }

    fn lock_once(&self, mode: u8) -> io::Result<()> {
        let mut body = Vec::with_capacity(9);
        body.extend_from_slice(&getpid().to_le_bytes());
        body.extend_from_slice(&self.fd.to_le_bytes());
        body.push(mode);
        call(self.port, OP_LOCK, &body, 0).map(drop)
    }
}

fn held(e: io::Error) -> TryLockError {
    match e.kind() {
        io::ErrorKind::WouldBlock => TryLockError::WouldBlock,
        _ => TryLockError::Error(e),
    }
}
