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

//! The band at the foot of the screen the window manager keeps for the
//! shell's dock, at scale 1: 0 when there is no dock.

use crate::wire::{call_payload_again, read_u32, HDR_LEN, NWMP_MAGIC};

const OP: u16 = 0x0012;
/// The reply: the header, the status, then the band.
const REPLY_LEN: usize = HDR_LEN + 4 + 4;

pub fn bottom_band(port: u32, request_id: u32) -> Result<u32, &'static str> {
    let mut rx = [0u8; REPLY_LEN];
    let n = call_payload_again(port, NWMP_MAGIC, OP, request_id, &[], &mut rx)?;
    if n < REPLY_LEN {
        return Err("wm bottom_band reply short");
    }
    read_u32(&rx, HDR_LEN + 4)
}
