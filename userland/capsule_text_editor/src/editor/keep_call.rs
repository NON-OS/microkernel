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

//! One keep-ask frame to Files and its answer, as the pick is called.

use alloc::vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_pick_wire::{pick_decode, PICK_HEADER, PICK_MAX_BODY};

use super::keep_ask::Answer;

const FILES: &[u8] = b"app.file_manager";
const WAIT_MS: u64 = 2_000;

/// Files' answer to `frame`, or None when Files is not open or is silent.
pub fn call(frame: &[u8]) -> Option<Answer> {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(FILES, Some(&mut port), Some(&mut pid)) < 0 || port == 0 || pid == 0 {
        return None;
    }
    let mut got = vec![0u8; PICK_HEADER + PICK_MAX_BODY];
    let n = ipc_call(u64::from(port), frame, &mut got[..], WAIT_MS);
    let f = pick_decode(got.get(..usize::try_from(n).ok()?)?)?;
    (f.op == frame.get(4).copied()?).then(|| (f.status, f.body.to_vec(), pid))
}
