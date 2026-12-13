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
//! A source asked again while the disk is not ready. Tide opens its model
//! early in the boot, and the kernel answers EAGAIN until the driver of the
//! disk that holds the plan is up (`src/syscall/microkernel/data/
//! import_read.rs`, BlockDeviceError::NotReady). Taken as a refusal, the
//! open fell back to the volume in memory, which in the 4 GB class has no
//! room for a 1065 MiB model, and the session failed at open with ENOSPC.
//! Each EAGAIN is asked again for as long as `wait` says to.

use super::source::Source;

/// The errno of the kernel for a disk that is not ready yet.
pub const EAGAIN: i64 = -11;

/// `source`, whose fills `wait` lets ask again on EAGAIN: it waits a
/// while and answers whether to try once more.
pub struct Ready<S> {
    pub source: S,
    pub wait: fn() -> bool,
}

impl<S: Source> Source for Ready<S> {
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64> {
        loop {
            match self.source.fill(bytes, at, len) {
                Err(EAGAIN) if (self.wait)() => continue,
                done => return done,
            }
        }
    }

    fn view(&mut self, n: usize) -> &[u8] {
        self.source.view(n)
    }
}
