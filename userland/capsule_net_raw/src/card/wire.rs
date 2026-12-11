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

//! One NNET call to the driver of the lab card, checked as its own answer.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::mk_ipc_call_timeout;

use super::{Card, HDR};

const MAGIC: u32 = 0x4E4E_4554; // "NNET"
const VERSION: u16 = 1;
const CALL_MS: u64 = 8;

impl Card {
    /// The body of a status-0 reply to `op`, or None.
    pub(super) fn call(&mut self, op: u16, body: &[u8], room: usize) -> Option<Vec<u8>> {
        self.rid = self.rid.wrapping_add(1).max(1);
        let mut req = vec![0u8; HDR + body.len()];
        req[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        req[4..6].copy_from_slice(&VERSION.to_le_bytes());
        req[6..8].copy_from_slice(&op.to_le_bytes());
        req[12..16].copy_from_slice(&self.rid.to_le_bytes());
        req[16..20].copy_from_slice(&u32::try_from(body.len()).ok()?.to_le_bytes());
        req[HDR..].copy_from_slice(body);
        let mut resp = vec![0u8; room];
        let n = mk_ipc_call_timeout(
            self.port,
            req.as_ptr(),
            req.len(),
            resp.as_mut_ptr(),
            resp.len(),
            CALL_MS,
        );
        let resp = resp.get(..usize::try_from(n).ok()?)?;
        let word = |at: usize| resp.get(at..at + 4).map(|b| [b[0], b[1], b[2], b[3]]);
        let ok = word(0).map(u32::from_le_bytes) == Some(MAGIC)
            && resp.get(6..8) == Some(&op.to_le_bytes()[..])
            && word(12).map(u32::from_le_bytes) == Some(self.rid)
            && word(HDR).map(i32::from_le_bytes) == Some(0);
        ok.then(|| resp[HDR + 4..].to_vec())
    }
}
