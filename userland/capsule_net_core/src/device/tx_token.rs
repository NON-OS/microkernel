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

//! smoltcp `TxToken` for `NicTxToken`: the frame is built in a fresh buffer of
//! the asked length, shown to the DNS reply check (dns_gate.rs), then sent
//! or held by `tx_hold::send_or_hold`.

use crate::device::tx_hold;
use crate::device::types::NicTxToken;

impl smoltcp::phy::TxToken for NicTxToken {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buf = alloc::vec![0u8; len];
        let r = f(&mut buf);
        crate::device::dns_gate::sent(&buf);
        tx_hold::send_or_hold(self.port, buf);
        r
    }
}
