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

// The net.sockets shorthands of the request/reply call (ipc.rs): `sk`
// unbounded, `sk_timed` under a deadline, and the two that hand back the
// status of the reply instead of checking it.

use super::consts::{SK_MAGIC, SK_NAME};
use super::ipc::{ipc, ipc_answer};
use crate::io;
use crate::vec::Vec;

pub(crate) fn sk(op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
    ipc(SK_NAME, SK_MAGIC, op, body, cap, 0)
}

// Like `sk`, but with a caller-chosen deadline for the recv/send paths that
// carry a socket timeout or nonblocking mode.
pub(crate) fn sk_timed(op: u16, body: &[u8], cap: usize, timeout_ms: u64) -> io::Result<Vec<u8>> {
    ipc(SK_NAME, SK_MAGIC, op, body, cap, timeout_ms)
}

// `sk_timed` with the reply's status returned instead of checked.
pub(crate) fn sk_answer(
    op: u16,
    body: &[u8],
    cap: usize,
    timeout_ms: u64,
) -> io::Result<(u16, Vec<u8>)> {
    ipc_answer(SK_NAME, SK_MAGIC, op, body, cap, timeout_ms)
}

// Like `sk_answer`, but a nonzero status is the outer Ok's Err rather than
// a tuple field, so a retryable status (E_NO_TRANSPORT, E_RX_EMPTY) matches
// alongside the Ok(rx) case instead of needing its own tuple destructure.
pub(crate) fn sk_status(
    op: u16,
    body: &[u8],
    cap: usize,
    timeout_ms: u64,
) -> io::Result<Result<Vec<u8>, u16>> {
    match ipc_answer(SK_NAME, SK_MAGIC, op, body, cap, timeout_ms)? {
        (0, rx) => Ok(Ok(rx)),
        (status, _) => Ok(Err(status)),
    }
}
