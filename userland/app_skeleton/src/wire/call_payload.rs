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

//! A call whose answer carries data, held as `call_status` is (call.rs).

use super::call::call_into;
use super::constants::HDR_LEN;
use super::read_i32::read_i32;

pub fn call_payload(
    port: u32,
    magic: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
    rx: &mut [u8],
) -> Result<usize, &'static str> {
    with_data(port, (magic, op, request_id), payload, rx, false)
}

/// `call_payload`, made once more when no answer came: for an op safe to
/// repeat.
pub fn call_payload_again(
    port: u32,
    magic: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
    rx: &mut [u8],
) -> Result<usize, &'static str> {
    with_data(port, (magic, op, request_id), payload, rx, true)
}

fn with_data(
    port: u32,
    call: (u32, u16, u32),
    payload: &[u8],
    rx: &mut [u8],
    repeat: bool,
) -> Result<usize, &'static str> {
    let n = call_into(port, call, payload, rx, repeat)?;
    if read_i32(rx, HDR_LEN)? != 0 {
        return Err("service returned error");
    }
    Ok(n)
}
