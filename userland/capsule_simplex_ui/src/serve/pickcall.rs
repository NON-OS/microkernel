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

//! One call on Files for a pick (nonos_pick_wire): its service looked up
//! anew for each call, so the answer carries the pid of the Files that gave
//! it, and a Files started again is not taken for the one the pick was in.

use alloc::vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_pick_wire::{PICK_HEADER, PICK_MAX_BODY};

use super::call::CALL_WAIT_MS;
use crate::model::pick_ask::{pick_answer, PickAnswer, PickAsk};

const FILES: &[u8] = b"app.file_manager";

/// Files' answer to `ask`; None while Files is not there or the answer
/// does not read.
pub fn pick_call(ask: &PickAsk) -> Option<PickAnswer> {
    let frame = ask.frame()?;
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(FILES, Some(&mut port), Some(&mut pid)) < 0 || port == 0 || pid == 0 {
        return None;
    }
    let mut got = vec![0u8; PICK_HEADER + PICK_MAX_BODY];
    let n = ipc_call(u64::from(port), &frame, &mut got[..], CALL_WAIT_MS);
    pick_answer(ask, got.get(..usize::try_from(n).ok()?)?, pid)
}
