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

//! One box call on the run role's inbox, the endpoint SERVE_ONE uses: the
//! frames differ by magic (nonos_serve_wire::boxed).

use alloc::vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_serve_wire::boxed::{BOX_HEADER, BOX_MAX_BODY, KEEP_SAVE};

use super::call::CALL_WAIT_MS;
use crate::model::box_ask::{answer, BoxAnswer, BoxAsk};

const SERVICE: &[u8] = b"linux.serve.app.simplex";
/// How long the save a closing window asks may take: as long as the shell
/// waits for a save before Power Off (nonos_serve_wire::save).
const SAVE_WAIT_MS: u64 = 5_000;

/// The box's answer to `ask`; None while the run role is not there or the
/// answer does not read.
pub fn box_call(ask: &BoxAsk) -> Option<BoxAnswer> {
    let frame = ask.frame()?;
    let mut port = 0u32;
    if service_lookup_into(&SERVICE, Some(&mut port), None) < 0 || port == 0 {
        return None;
    }
    let mut got = vec![0u8; BOX_HEADER + BOX_MAX_BODY];
    let wait = match ask {
        BoxAsk::Keep(KEEP_SAVE) => SAVE_WAIT_MS,
        _ => CALL_WAIT_MS,
    };
    let n = ipc_call(u64::from(port), &frame, &mut got[..], wait);
    answer(ask, got.get(..usize::try_from(n).ok()?)?)
}
