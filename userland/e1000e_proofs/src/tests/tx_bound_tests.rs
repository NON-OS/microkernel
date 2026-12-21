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

//! The send handler's own bounds, whatever the loop in front of it checks
//! first: a body short of a header or past a frame, and a length that
//! disagrees with the body, are answered and nothing is posted.

use nonos_libc::{line_up_requests, replies};

use super::serve::status;
use crate::constants::regs::REG_TDT;
use crate::constants::Family;
use crate::constants::{MAX_ETHERNET_FRAME, MIN_ETHERNET_FRAME};
use crate::model::memory::Memory;
use crate::model::window::i82574;
use crate::protocol::{Request, E_INVAL, E_MSGSIZE, OP_TX_PACKET};
use crate::server::handlers::tx_packet::handle;

#[test]
fn the_send_handler_checks_its_own_bounds() {
    let bar = i82574();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar, Family::I82574, 0x10D3);
    let mut tx = vec![0u8; 256];
    line_up_requests(&[]);
    for len in [MIN_ETHERNET_FRAME - 1, MAX_ETHERNET_FRAME + 1] {
        let body = vec![0u8; len];
        let req = Request { op: OP_TX_PACKET, flags: 0, request_id: 1, payload_len: len as u32 };
        handle(7, &mut d, &req, &body, &mut tx);
    }
    let req = Request { op: OP_TX_PACKET, flags: 0, request_id: 1, payload_len: 59 };
    handle(7, &mut d, &req, &[0; 60], &mut tx);
    let codes: Vec<i32> = replies().iter().map(|r| status(&r.1)).collect();
    assert_eq!(codes, [E_INVAL, E_INVAL, E_MSGSIZE]);
    assert_eq!((d.tx.tail, bar.wrote32(REG_TDT)), (0, 0), "nothing posted");
}
