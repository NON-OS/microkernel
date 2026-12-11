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

use alloc::vec::Vec;

use nonos_libc::mk_cap_check;

use super::util::split_caller;
use crate::server::fs_gate::CAP_FOREIGN_EXEC;
use crate::protocol::{encode_response, Request, OP_USAGE};
use crate::store::Store;

// Payload: u32 caller_pid. Reply body: u32 file_count, u64 bytes_used,
// u32 max_files, then u64 budget and u64 free (the clients' byte budget and
// what of it is free), which a caller reading only the first 16 bytes skips.
pub fn usage(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let caller = match split_caller(req.payload, sender_pid) {
        Ok((caller, _)) => caller,
        Err(s) => return encode_response(OP_USAGE, req.flags, req.request_id, s, &[]),
    };
    // The hidden trees' own caller, and the kernel, are told the exact
    // totals; anyone else their share rounded up (store/fdtable/usage.rs).
    let own = caller == 0 || mk_cap_check(caller, CAP_FOREIGN_EXEC);
    let (files, bytes, max) = if own { store.usage() } else { store.usage_seen() };
    let (budget, free) = store.space(own);
    let mut body = Vec::with_capacity(32);
    body.extend_from_slice(&files.to_le_bytes());
    body.extend_from_slice(&bytes.to_le_bytes());
    body.extend_from_slice(&max.to_le_bytes());
    body.extend_from_slice(&budget.to_le_bytes());
    body.extend_from_slice(&free.to_le_bytes());
    encode_response(OP_USAGE, req.flags, req.request_id, 0, &body)
}
