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

//! A call to a desktop service, held to `CALL_WAIT_MS`. A call with no
//! answer in time says so on one line, with the service and the op, and is
//! made once more only by the callers of an op that is safe to repeat
//! (`*_again`): reads, and ops the service keys by what they name, as an
//! open of a window id the window manager already shows.

use alloc::vec;

use nonos_libc::ipc_call;

use super::answer::{answer, service, tries, CALL_WAIT_MS, NO_ANSWER};
use super::builder::build_request;
use super::constants::HDR_LEN;
use super::read_i32::read_i32;

pub fn call_status(
    port: u32,
    magic: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
) -> Result<i32, &'static str> {
    status(port, (magic, op, request_id), payload, false)
}

/// `call_status`, made once more when no answer came: for an op safe to
/// repeat.
pub fn call_status_again(
    port: u32,
    magic: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
) -> Result<i32, &'static str> {
    status(port, (magic, op, request_id), payload, true)
}

fn status(
    port: u32,
    (magic, op, request_id): (u32, u16, u32),
    payload: &[u8],
    repeat: bool,
) -> Result<i32, &'static str> {
    let mut rx = vec![0u8; HDR_LEN + 4];
    call_into(port, (magic, op, request_id), payload, &mut rx, repeat)?;
    read_i32(&rx, HDR_LEN)
}

/// One request, `tries(repeat)` calls at most, into `rx`: the length of the
/// answer.
pub(super) fn call_into(
    port: u32,
    (magic, op, request_id): (u32, u16, u32),
    payload: &[u8],
    rx: &mut [u8],
    repeat: bool,
) -> Result<usize, &'static str> {
    let tx = build_request(magic, op, request_id, payload);
    let mut got = Err(NO_ANSWER);
    for _ in 0..tries(repeat) {
        got = answer(ipc_call(port as u64, &tx, &mut rx[..], CALL_WAIT_MS));
        if got != Err(NO_ANSWER) {
            return got;
        }
        say_missed(magic, op);
    }
    got
}

fn say_missed(magic: u32, op: u16) {
    let line = crate::log_line::Line::new(b"APP-CALL")
        .text(service(magic))
        .text(b" op ")
        .num(i64::from(op))
        .text(b" had no answer in ")
        .num(CALL_WAIT_MS as i64)
        .text(b" ms");
    let _ = crate::log_line::say(&line);
}
