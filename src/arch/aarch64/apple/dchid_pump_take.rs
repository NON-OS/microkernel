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

//! What the FIFO from MTP holds taken in by the pump (dchid_pump.rs): a header
//! and then the rest it says, as far as the bytes are there.

use super::dchid_frame::{rest_len, HDR_LEN};
use super::dchid_pump::Pump;
use super::dchid_pump_route::route;
use super::dchid_start::{Action, Start, StartError};
use super::dockchannel::{Channel, ChannelRegs};

impl Pump {
    /// The bytes that are there, up to one packet; true when that is whole or
    /// refused.
    pub(super) fn take<R: ChannelRegs>(
        &mut self,
        ch: &Channel<R>,
        start: &mut Start,
        report: impl FnMut(u8, u8, &[u8]),
        action: impl FnMut(Action),
    ) -> Result<bool, StartError> {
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
