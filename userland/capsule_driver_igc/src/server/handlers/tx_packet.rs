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

//! `OP_TX_PACKET`. A frame is answered once it is queued, not once it is on
//! the wire: completion is what `reclaim` observes, and a ring with no free
//! slot answers `E_AGAIN` rather than overwriting a descriptor the part
//! still owns.

use crate::constants::queue::TX_DESC_COUNT;
use crate::constants::regs::REG_TDT;
use crate::constants::{MAX_ETHERNET_FRAME, MIN_ETHERNET_FRAME};
use crate::protocol::{Request, E_AGAIN, E_INVAL, E_MSGSIZE, MAX_TX_PAYLOAD_BYTES};
use crate::server::error::reply_with_status;
use crate::server::tx_watch;
use crate::setup::Driver;

/*
 * SAFETY for every unsafe in this file: `buffer_va(tail)` is slot `tail` of
 * the TX buffer grant, TX_BUFFER_LEN bytes, and the body is at most
 * MAX_ETHERNET_FRAME; `driver.regs` carries the BAR0 base with REG_TDT in it.
 */
pub fn handle(sender: u32, driver: &mut Driver, req: &Request, body: &[u8], tx: &mut [u8]) {
    if req.payload_len as usize != body.len() {
        reply_with_status(sender, tx, req, E_MSGSIZE);
        return;
    }
    if body.len() < MIN_ETHERNET_FRAME
        || body.len() > MAX_ETHERNET_FRAME
        || body.len() as u32 > MAX_TX_PAYLOAD_BYTES
    {
        reply_with_status(sender, tx, req, E_INVAL);
        return;
    }
    let clean = driver.tx.clean;
    driver.tx.reclaim();
    tx_watch::check(driver, driver.tx.clean != clean);
    if driver.tx.full() {
        reply_with_status(sender, tx, req, E_AGAIN);
        return;
    }
    let dst = driver.tx.buffer_va(driver.tx.tail) as *mut u8;
    // SAFETY: `dst` is slot `tail` of the TX buffer grant, TX_BUFFER_LEN bytes, and
    // the body was checked to be at most MAX_ETHERNET_FRAME above.
    unsafe { core::ptr::copy_nonoverlapping(body.as_ptr(), dst, body.len()) };
    let idx = driver.tx.post(body.len() as u16);
    let next_tdt = ((idx as u32) + 1) % (TX_DESC_COUNT as u32);
    // The frame and descriptor are plain stores; TDT is what lets the part read them.
    nonos_libc::dma_wmb();
    // SAFETY: `regs` carries the broker-mapped BAR0 base and REG_TDT is a 32-bit
    // register inside it, each read and written volatile at that width.
    unsafe { driver.regs.w32(REG_TDT, next_tdt) };
    reply_with_status(sender, tx, req, 0);
}
