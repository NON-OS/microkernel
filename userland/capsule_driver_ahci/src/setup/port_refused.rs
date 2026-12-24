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

//! A port whose memory the kernel would not grant, said in plain words. Its
//! command list, command table, FIS area and data buffer are granted one
//! after another when the port comes up (engine/port_map.rs), and those
//! grants are the only broker calls it makes then; on a machine with too
//! little memory free one is refused, the port is not used, and this line
//! comes before the port's line of registers so the reason is read first.

use crate::engine::Port;
use crate::error::{AhciError, AhciResult};
use crate::log::Line;

pub const REFUSED: &[u8] = b"the kernel refused the memory for its command list and buffers; too little memory is free, so the disk on it is not used";

pub(super) fn say_refused(index: u8, up: &AhciResult<Port>) {
    if let Err(AhciError::BrokerCallFailed(_)) = up {
        Line::new().text(b"port ").num(u64::from(index)).text(b": ").text(REFUSED).send();
    }
}
