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

//! authenticatorGetInfo over the key's channel: the one CTAP2 command that
//! needs no credential and no touch, asked once at bind. Keep-alives are
//! waited through; the answer is the first whole CBOR message on the
//! channel, while `wait` says there is time.

use alloc::vec::Vec;
use nonos_usbnet::Bus;

use super::assemble::Assembler;
use super::frame::{Cid, CMD_CBOR, PACKET};
use super::heard::Heard;
use super::talk::{send, E_IO, E_TIMEDOUT};

/// The command byte of authenticatorGetInfo (CTAP 2.1 section 6).
pub const GET_INFO: u8 = 0x04;

/// The key's answer to GetInfo on `cid`, endpoints `dci` (IN, OUT).
pub fn get_info<B: Bus>(
    bus: &mut B,
    dci: (u8, u8),
    cid: Cid,
    mut wait: impl FnMut() -> bool,
) -> Result<Vec<u8>, i32> {
    send(bus, dci.1, cid, CMD_CBOR, &[GET_INFO])?;
    let mut asm = Assembler::new(cid);
    let mut p = [0u8; PACKET];
    while wait() {
        let Some(n) = bus.interrupt_in_poll(dci.0, &mut p)? else { continue };
        match asm.feed(&p[..n.min(PACKET)]) {
            Heard::Message(CMD_CBOR, data) => return Ok(data),
            Heard::Error(_) | Heard::Broken => return Err(E_IO),
            _ => {}
        }
    }
    Err(E_TIMEDOUT)
}
