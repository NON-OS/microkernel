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

//! The send path's own bounds, whatever the loop in front of it checks
//! first: the handler answers a body past a frame, or a length that
//! disagrees with it, and posts nothing; and only the last descriptor
//! carries End Of Ring, so the part wraps there and nowhere else.

use nonos_libc::{line_up_requests, replies};

use super::memory::Memory;
use super::model::window;
use super::serve::status;
use crate::constants::queue::TX_DESC_COUNT;
use crate::constants::regs::DESC_EOR;
use crate::constants::MAX_ETHERNET_FRAME;
use crate::protocol::{Request, E_INVAL, E_MSGSIZE, OP_TX_PACKET};
use crate::queue::desc::desc;
use crate::server::handlers::tx_packet::handle;
use crate::tx::send;

#[test]
fn the_send_handler_checks_its_own_bounds() {
    let bar = window();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    let mut tx = vec![0u8; 256];
    line_up_requests(&[]);
    let big = vec![0u8; MAX_ETHERNET_FRAME + 1];
    let req = Request { op: OP_TX_PACKET, flags: 0, request_id: 1, payload_len: big.len() as u32 };
    handle(7, &mut d, &req, &big, &mut tx);
    handle(7, &mut d, &Request { payload_len: 59, ..req }, &[0; 60], &mut tx);
    let codes: Vec<i32> = replies().iter().map(|r| status(&r.1)).collect();
    assert_eq!((codes, d.tx.cur), (vec![E_INVAL, E_MSGSIZE], 0));
}

#[test]
fn only_the_last_descriptor_ends_the_ring() {
    let bar = window();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    d.tx.cur = TX_DESC_COUNT - 2;
    send(&mut d, &[1; 60]);
    send(&mut d, &[2; 60]);
    send(&mut d, &[3; 60]);
    // SAFETY: the three slots are inside the ring `mem` holds.
    let eor = [TX_DESC_COUNT - 2, TX_DESC_COUNT - 1, 0]
        .map(|i| unsafe { desc(d.tx.desc_va, i) }.opts1 & DESC_EOR != 0);
    assert_eq!((eor, d.tx.cur), ([false, true, false], 1));
}
