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

//! Reads and seeks on a handle of the bundles. Every byte comes from the
//! kernel, checked against its chunk hash at the read; vfs keeps none.

use alloc::vec::Vec;

use super::calls::{read as kernel_read, Fault};
use super::shelf::Shelf;
use crate::store::{SeekWhence, StoreError};

/// The most one read asks of the kernel, the most one kernel call answers.
const READ_MAX: u64 = 1 << 20;

impl Shelf {
    /// Up to `max` bytes from the position of the handle, which moves past
    /// them; none at or past the end, without asking the kernel.
    pub fn read(&self, fd: u32, owner: u32, max: usize) -> Result<Vec<u8>, StoreError> {
        let mut st = self.state.borrow_mut();
        let o = *st.handle(fd, owner)?;
        if !st.serves(o.mount) || !st.serves(o.from) {
            return Err(StoreError::Io);
        }
        let max = u64::try_from(max).unwrap_or(u64::MAX);
        let n = max.min(o.len.saturating_sub(o.pos)).min(READ_MAX);
        let size = usize::try_from(n).map_err(|_| StoreError::Inval)?;
        let at = o.offset.checked_add(o.pos).ok_or(StoreError::Inval)?;
        let mut out = Vec::new();
        out.try_reserve_exact(size).map_err(|_| StoreError::Full)?;
        out.resize(size, 0);
        match kernel_read(o.from, at, &mut out) {
            Ok(()) => {}
            Err(Fault::Refused) => {
                st.refuse(o.from, "a chunk failed its hash");
                return Err(StoreError::Io);
            }
            Err(Fault::Busy) => return Err(StoreError::WouldBlock),
            Err(Fault::Past | Fault::Denied | Fault::Io) => return Err(StoreError::Io),
        }
        st.handle(fd, owner)?.pos = o.pos.saturating_add(n);
        Ok(out)
    }

    pub fn seek(
        &self,
        fd: u32,
        owner: u32,
        whence: SeekWhence,
        off: i64,
    ) -> Result<u64, StoreError> {
        let mut st = self.state.borrow_mut();
        let o = st.handle(fd, owner)?;
        let base = match whence {
            SeekWhence::Set => 0,
            SeekWhence::Cur => o.pos,
            SeekWhence::End => o.len,
        };
        let to = i128::from(base).checked_add(i128::from(off)).ok_or(StoreError::Inval)?;
        o.pos = u64::try_from(to).map_err(|_| StoreError::Inval)?;
        Ok(o.pos)
    }
}
