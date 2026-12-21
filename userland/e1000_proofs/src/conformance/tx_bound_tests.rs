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

//! The send path's own bounds, whatever is in front of it: the handler
//! answers a body past a frame, or a length that disagrees with it,
//! without posting; and reclaim stops at the tail though every slot
//! still shows DD from the lap before.

use nonos_libc::{line_up_requests, replies};

use super::memory::Memory;
use super::model::window;
use super::serve::status;
use crate::constants::queue::{TX_DESC_COUNT, TX_STATUS_DD};
use crate::constants::regs::REG_TDT;
use crate::constants::MAX_ETHERNET_FRAME;
use crate::protocol::{Request, E_INVAL, E_MSGSIZE, OP_TX_PACKET};
use crate::server::handlers::tx_packet::handle;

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
    assert_eq!(codes, [E_INVAL, E_MSGSIZE]);
    assert_eq!((d.tx.tail, bar.wrote32(REG_TDT)), (0, 0), "nothing posted");
}

#[test]
fn reclaim_stops_at_the_tail_though_stale_slots_show_done() {
    let mut mem = Memory::new();
    for d in mem.tx.iter_mut() {
        d.status = TX_STATUS_DD;
    }
    let mut ring = mem.tx_ring();
    (ring.clean, ring.tail) = (5, 5);
    ring.reclaim();
    assert_eq!(ring.clean, 5, "an empty ring stays empty");
    ring.tail = (TX_DESC_COUNT - 1) as u16;
    ring.reclaim();
    assert_eq!(ring.clean, ring.tail, "every posted slot, and not one more");
}
