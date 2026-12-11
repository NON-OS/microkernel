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

//! The probe one client of net.raw: find it, and make a call.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_ipc_call, slice::service::service_lookup_into};
use nonos_raw_wire::*;

use crate::io::pause;

/// net.raw service port, and the last request id used.
pub(crate) struct Raw {
    port: u64,
    rid: u32,
}

impl Raw {
    pub(crate) fn find() -> Option<Raw> {
        let name = b"net.raw";
        for _ in 0..300 {
            let (mut port, mut pid) = (0u32, 0u32);
            if service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid)) >= 0 && port != 0 {
                return Some(Raw { port: u64::from(port), rid: 0 });
            }
            pause(100);
        }
        None
    }

    /// A call status and reply body.
    pub(crate) fn call(&mut self, op: u16, body: &[u8]) -> (i32, Vec<u8>) {
        self.rid = self.rid.wrapping_add(1).max(1);
        let mut req = vec![0u8; MAX_REQUEST];
        let Some(len) = request(&mut req, op, self.rid, body) else { return (E_BAD, vec![]) };
        let mut resp = vec![0u8; MAX_REPLY];
        let n = mk_ipc_call(self.port, req.as_ptr(), len, resp.as_mut_ptr(), resp.len());
        let got = usize::try_from(n).ok().and_then(|n| resp.get(..n));
        match got.and_then(|r| answer(r, op, self.rid)) {
            Some((status, body)) => (status, body.to_vec()),
            None => (E_IO, vec![]),
        }
    }
}
