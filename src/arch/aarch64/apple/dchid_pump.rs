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

//! The HID transport of MTP run over its DockChannel (docs/apple/input.md): each
//! step sends what the start (dchid_start.rs) has queued, a packet at a
//! time and resumed where the FIFO filled, and takes in what the FIFO
//! holds, a header and then the rest it says, into a buffer of the largest
//! packet the header can describe. A whole packet is decoded
//! (dchid_frame.rs): a reply closes the command it answers, an event goes
//! to the start, a report to the caller. A packet refused is counted and
//! dropped. A command has COMMAND_NS, the second of Linux, to go into the
//! FIFO whole and as long from there to be answered, or it fails.
//! Pure over the channel registers and the clock of the caller.

extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

use super::dchid_frame::{rest_len, HDR_LEN};
use super::dchid_pump_route::route;
use super::dchid_start::{Action, Start, StartError};
use super::dockchannel::{Channel, ChannelRegs};

/// The largest packet: a header, a body of 0xfffc, its checksum.
pub const PACKET_MAX: usize = HDR_LEN + 0xfffc + 4;
pub const COMMAND_NS: u64 = 1_000_000_000;

pub struct Pump {
    rx: Vec<u8>,
    have: usize,
    /// Bytes the packet being read needs in all; HDR_LEN until its header.
    want: usize,
    tx: [u8; 128],
    tx_len: usize,
    tx_sent: usize,
    sent_at: u64,
    /// Packets refused: a header out of form or a wrong sum.
    pub refused: u32,
    /// Packets taken whole.
    pub taken: u32,
    /// A command failed that the FIFO had not taken whole, and has not since.
    pub stuck: bool,
}

impl Default for Pump {
    fn default() -> Self {
        Pump {
            rx: vec![0; PACKET_MAX],
            have: 0,
            want: HDR_LEN,
            tx: [0; 128],
            tx_len: 0,
            tx_sent: 0,
            sent_at: 0,
            refused: 0,
            taken: 0,
            stuck: false,
        }
    }
}

impl Pump {
    /// One round at time `now`: commands out, bytes in, whole packets
    /// handled. `report` takes, as (kind, interface, bytes), each
    /// the HID descriptor of the interface as its init event carries it
    /// (`hid_relay::KIND_DESCRIPTOR`) and each device report
    /// (`KIND_REPORT`);
    /// `action` each thing the start asks of the caller. True when a packet
    /// was taken, so more may be waiting.
    pub fn step<R: ChannelRegs>(
        &mut self,
        ch: &Channel<R>,
        start: &mut Start,
        now: u64,
        report: impl FnMut(u8, u8, &[u8]),
        action: impl FnMut(Action),
    ) -> Result<bool, StartError> {
        // Also one the FIFO has not taken whole: it may never take the rest.
        if start.waiting() && now.saturating_sub(self.sent_at) >= COMMAND_NS {
            start.timed_out();
            self.stuck = self.tx_sent < self.tx_len;
        }
        if self.tx_sent == self.tx_len {
            start.enable_again()?;
            if let Some(n) = start.next_command(&mut self.tx) {
                (self.tx_len, self.tx_sent, self.sent_at) = (n, 0, now);
            }
        }
        let part = self.tx_sent < self.tx_len;
        self.tx_sent += ch.send(&self.tx[self.tx_sent..self.tx_len]);
        if part && self.tx_sent == self.tx_len {
            self.sent_at = now;
        }
        self.stuck &= self.tx_sent < self.tx_len;
        while self.have < self.want {
            let got = ch.recv(&mut self.rx[self.have..self.want]);
            if got == 0 {
                return Ok(false);
            }
            self.have += got;
            if self.have == HDR_LEN && self.want == HDR_LEN {
                let hdr: [u8; HDR_LEN] = self.rx[..HDR_LEN].try_into().unwrap_or([0; HDR_LEN]);
                match rest_len(&hdr) {
                    Ok(rest) => self.want = HDR_LEN + rest,
                    // The step ends here: a FIFO that reads as all ones
                    // would hand out such headers for ever.
                    Err(_) => {
                        self.refused = self.refused.saturating_add(1);
                        self.have = 0;
                        return Ok(true);
                    }
                }
            }
        }
        let n = self.have;
        (self.have, self.want) = (0, HDR_LEN);
        if route(&self.rx[..n], start, report, action)? {
            self.taken = self.taken.saturating_add(1);
            return Ok(true);
        }
        self.refused = self.refused.saturating_add(1);
        Ok(true)
    }
}
