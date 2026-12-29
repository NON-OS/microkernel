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

//! The shell ops for what the compositor holds (accessibility, and the
//! displays' arrangement and scales), called with Settings' own pid on them;
//! the shell checks that pid and passes the body to the compositor.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use super::shell_wire::{answer, request, want, ANSWER_MAX, BODY_MAX, E_IO, HDR_LEN, STATUS_LEN};

const SHELL: &[u8] = b"desktop_shell";
pub const OP_ACCESSIBILITY: u16 = 0x0009;
pub const OP_ACCESSIBILITY_GET: u16 = 0x000A;
pub const OP_DISPLAY_LAYOUT: u16 = 0x000B;
pub const OP_DISPLAY_SCALE: u16 = 0x000C;
pub const OP_DISPLAY_ARRANGEMENT: u16 = 0x000D;
pub const OP_DISPLAY_BRIGHTNESS: u16 = 0x000E;
pub const OP_LOCK_PROMPT: u16 = 0x0011;
pub const OP_LOCK_STANDING: u16 = 0x0012;
const TIMEOUT_MS: u64 = 1000;

/// Call `op` with `body`; the payload of the answer is copied into `out`.
pub fn call(op: u16, body: &[u8], out: &mut [u8]) -> Result<(), i32> {
    let mut tx = [0u8; HDR_LEN + BODY_MAX];
    let n = request(op, body, &mut tx)?;
    let want = want(out.len())?;
    let mut port: u32 = 0;
    let rc = service_lookup_into(SHELL, Some(&mut port), None);
    if rc != 0 || port == 0 {
        return Err(E_IO);
    }
    let mut rx = [0u8; HDR_LEN + STATUS_LEN + ANSWER_MAX];
    let got = ipc_call(port as u64, &tx[..n], &mut rx[..want], TIMEOUT_MS);
    answer(&rx[..want], got, out)
}
