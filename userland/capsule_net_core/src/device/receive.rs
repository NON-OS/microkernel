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

//! `receive`: the next frame for smoltcp, from the batch path when the driver
//! serves batches, else one OP_RX_PACKET poll while the poll window is open;
//! a frame the DNS reply check drops (dns_gate.rs) is passed over.

use crate::device::poll_window;
use crate::device::rx;
use crate::device::types::{NicRxToken, NicTxToken};
use crate::device::{dns_gate, rx_batch, rx_probe};

pub fn receive(port: u32) -> Option<(NicRxToken, NicTxToken)> {
    loop {
        let frame = next(port)?;
        if dns_gate::admit(&frame) {
            return Some((NicRxToken(frame), NicTxToken { port }));
        }
    }
}

/// The next frame the driver holds, before the DNS reply check.
fn next(port: u32) -> Option<alloc::vec::Vec<u8>> {
    if rx_probe::serves(port) {
        return rx_batch::next(port);
    }
    if !poll_window::poll_open() {
        return None;
    }
    rx::poll_frame(port)
}
