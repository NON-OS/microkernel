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

//! The request loop: each message received, decoded and dispatched to
//! its operation's handler; anything that does not decode is refused. From
//! the kernel (sender 0) only an eject notice for this card is read.

use alloc::vec;

use nonos_libc::ipc_recv_from;

use crate::constants::MAX_ETHERNET_FRAME;
use crate::notice::dgon_eject;
use crate::protocol::{
    decode_request, E_INVAL, E_MSGSIZE, HDR_LEN, RESP_HDR_LEN, RX_PAYLOAD_PREFIX_LEN,
    STATS_PAYLOAD_LEN, STATUS_LEN,
};
use crate::server::dispatch::dispatch;
use crate::server::error::{reply_decode_failed, reply_with_status};
use crate::setup::Driver;

const SERVICE_INBOX: u64 = 0;

pub fn run(driver: &mut Driver) -> ! {
    let rx_len = HDR_LEN + MAX_ETHERNET_FRAME;
    let tx_len = RESP_HDR_LEN
        + STATUS_LEN
        + core::cmp::max(RX_PAYLOAD_PREFIX_LEN + MAX_ETHERNET_FRAME, STATS_PAYLOAD_LEN);
    let mut rx = vec![0u8; rx_len];
    let mut tx = vec![0u8; tx_len];
    let mut kept = None;

    loop {
        let mut sender: u32 = 0;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..rx_len], 0, &mut sender, None);
        if !nonos_libc::recv_ready(n) {
            continue;
        }
        let len = n as usize;
        if sender == 0 {
            if dgon_eject(&rx[..len], 0) == Some(driver.device_id) {
                super::eject::give_back(driver);
            }
            continue;
        }
        let req = match decode_request(&rx[..len]) {
            Some(r) => r,
            None => {
                reply_decode_failed(sender, &mut tx, E_INVAL);
                continue;
            }
        };
        let body_end = HDR_LEN.saturating_add(req.payload_len as usize);
        if body_end != len {
            reply_with_status(sender, &mut tx, &req, E_MSGSIZE);
            continue;
        }
        let body = &rx[HDR_LEN..body_end];
        dispatch(sender, driver, &req, body, &mut kept, &mut tx);
    }
}
